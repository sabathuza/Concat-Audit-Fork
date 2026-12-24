// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! One-at-a-time job slots for long-running work.
//!
//! Export, transcription and model downloads are all "one at a time", and
//! a doc comment cannot enforce that: two exports would race each other's
//! temp files, and a cancel flag shared between runs would let a second
//! start clear it out from under the first. [`SingleFlight`] makes the
//! invariant code: `begin` refuses a second
//! concurrent job, and every run gets its own cancel flag, so a cancel can
//! only ever stop the job that is actually running and a new job can never be
//! un-cancelled by a stale start or stopped by a stale cancel.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub use concat_sched as sched;

/// The process's one scheduler, opened the first time a job is handed to
/// it and sized to this machine's cores and memory.
///
/// One, because what it is for is one owner of how much of the machine is
/// in use: every export, analysis and decode ahead in the process, the
/// window's and the API's alike, takes its turn and its cores here, where
/// each used to bring threads of its own and none knew of the others.
pub fn scheduler() -> &'static concat_sched::Scheduler {
    static SCHEDULER: OnceLock<concat_sched::Scheduler> = OnceLock::new();
    SCHEDULER.get_or_init(|| {
        let machine = concat_sched::Machine::detect(crate::memory::total());
        let budget = concat_sched::Budget::for_machine(machine);
        log::info!("jobs: {budget}");
        concat_sched::Scheduler::new(concat_sched::Config::new(budget).events(|event| {
            // A job on the frame's lane or among the short ones that ran
            // for seconds belongs with the long jobs, where it cannot hold
            // up the monitor's frames: said, so it is found.
            if let concat_sched::Event::Finished {
                job,
                ran: Some(ran),
                ..
            } = event
                && matches!(job.lane, concat_sched::Lane::Frame | concat_sched::Lane::Io)
                && *ran > SHORT
            {
                log::warn!(
                    "jobs: {} held a {} worker for {}; work that long belongs with the long jobs",
                    job.label,
                    job.lane.name(),
                    concat_log::span(*ran)
                );
            }
        }))
    })
}

/// The longest a job on the frame's lane or among the short ones is
/// expected to run. A frame decoded from a keyframe seconds away, or a
/// probe of a large import, is a second or two.
const SHORT: std::time::Duration = std::time::Duration::from_secs(5);

/// The slot: at most one running job, identified by its own cancel flag.
pub struct SingleFlight {
    slot: Mutex<Option<Arc<AtomicBool>>>,
}

impl Default for SingleFlight {
    fn default() -> Self {
        Self::new()
    }
}

impl SingleFlight {
    /// An empty slot.
    pub fn new() -> Self {
        Self {
            slot: Mutex::new(None),
        }
    }

    /// Claims the slot for a new job, or reports the one already running.
    ///
    /// `what` is the user-facing job name ("export", "transcription", ...).
    pub fn begin(self: &Arc<Self>, what: &str) -> Result<Job, String> {
        let mut slot = self
            .slot
            .lock()
            .map_err(|_| format!("{what} state poisoned"))?;
        if slot.is_some() {
            return Err(format!(
                "a {what} is already running - wait for it or cancel it first"
            ));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *slot = Some(Arc::clone(&cancel));
        Ok(Job {
            owner: Arc::clone(self),
            cancel,
            _awake: crate::awake::Awake::hold(),
        })
    }

    /// Whether a job currently holds the slot.
    pub fn is_busy(&self) -> bool {
        self.slot.lock().map(|slot| slot.is_some()).unwrap_or(false)
    }

    /// Cancels the running job. Idle is a harmless no-op.
    pub fn cancel(&self) {
        if let Ok(slot) = self.slot.lock()
            && let Some(cancel) = slot.as_ref()
        {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// A claim on the slot, released on drop - however the job ended, panic
/// included, the slot frees and the next `begin` succeeds.
pub struct Job {
    owner: Arc<SingleFlight>,
    cancel: Arc<AtomicBool>,
    /// The machine kept awake while the job runs: a phone's screen on, a
    /// computer out of sleep (#695).
    _awake: crate::awake::Awake,
}

impl Job {
    /// This run's stop flag, for the worker to poll.
    pub fn cancel_flag(&self) -> &AtomicBool {
        &self.cancel
    }

    /// An owned handle on the same flag, for callbacks that outlive borrows
    /// of the job (an FFI progress callback must be `'static`).
    pub fn cancel_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }

    /// Whether this run has been asked to stop.
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.owner.slot.lock() {
            // Release only our own claim. Guards are one-per-begin so the
            // check is belt and braces, but it makes a stale drop harmless.
            if slot
                .as_ref()
                .is_some_and(|flag| Arc::ptr_eq(flag, &self.cancel))
            {
                *slot = None;
            }
        }
    }
}

/// The directory chain from a job cache folder back through its project cache root.
fn tripwire_directory_chain(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut chain = Vec::new();
    let mut current = dir;
    chain.push(current.to_path_buf());
    while current.file_name().and_then(|name| name.to_str()) != Some("cache") {
        let Some(parent) = current.parent() else {
            break;
        };
        if parent == current {
            break;
        }
        current = parent;
        chain.push(current.to_path_buf());
    }
    chain.reverse();
    chain
}

fn real_tripwire_directory(dir: &std::path::Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(dir) else {
        return false;
    };
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    true
}

fn safe_tripwire_directory(dir: &std::path::Path) -> bool {
    tripwire_directory_chain(dir)
        .iter()
        .all(|component| real_tripwire_directory(component))
}

fn ensure_tripwire_directory(dir: &std::path::Path) -> Result<(), String> {
    for component in tripwire_directory_chain(dir) {
        match std::fs::symlink_metadata(&component) {
            Ok(metadata) => {
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    return Err(format!("refusing linked or non-directory job marker folder {}", component.display()));
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if metadata.file_attributes() & 0x400 != 0 {
                        return Err(format!("refusing reparse-point job marker folder {}", component.display()));
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir(&component)
                    .map_err(|error| format!("could not create {}: {error}", component.display()))?;
            }
            Err(error) => return Err(format!("{}: {error}", component.display())),
        }
    }
    Ok(())
}

fn regular_tripwire_file(path: &std::path::Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return false;
    };
    metadata.is_file() && !metadata.file_type().is_symlink()
}

/// A file that says a job is running on the folder it names, removed
/// when the job ends by any road the process survives: done, failed,
/// cancelled. Left behind, it says the process died inside the job.
///
/// A job the window starts by itself whenever its work is outstanding -
/// a smart stroke's regions - would otherwise start again on the next
/// open and take the app down with it again: a project that closed the
/// app every time it was opened, with the person's edits shut inside it.
/// The window skips a tripped job and says so; the work is redone only
/// when the person asks for it anew.
pub struct Tripwire {
    path: std::path::PathBuf,
    armed: bool,
}

impl Tripwire {
    const FILE: &'static str = "running";

    /// Marks `dir` as having a job running on it. A folder that cannot
    /// be written to gets no mark, and the job runs unguarded.
    pub fn arm(dir: &std::path::Path) -> Tripwire {
        let path = dir.join(Self::FILE);
        let armed = match ensure_tripwire_directory(dir) {
            Ok(()) => match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => match std::io::Write::write_all(
                    &mut file,
                    std::process::id().to_string().as_bytes(),
                ) {
                    Ok(()) => true,
                    Err(error) => {
                        drop(file);
                        if safe_tripwire_directory(dir) && regular_tripwire_file(&path) {
                            let _ = std::fs::remove_file(&path);
                        }
                        log::warn!("could not write job marker {}: {error}", path.display());
                        false
                    }
                },
                Err(error) => {
                    log::warn!("could not create job marker {} exclusively: {error}", path.display());
                    false
                }
            },
            Err(error) => {
                log::warn!("could not mark {} as running: {error}", dir.display());
                false
            }
        };
        Tripwire { path, armed }
    }

    /// The mark's own file.
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// Takes the mark off `dir`, for a job the person has asked to be
    /// tried again.
    pub fn clear(dir: &std::path::Path) {
        if !safe_tripwire_directory(dir) {
            return;
        }
        let path = dir.join(Self::FILE);
        if std::fs::symlink_metadata(&path).is_ok() {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Whether a job on `dir` was running when its process died: the mark
    /// is there and the process that left it is not running any more. A
    /// second Concat open beside the first sees the first's mark as a job
    /// running, not as a death. Only meaningful while no job on `dir` is
    /// running in this process.
    pub fn tripped(dir: &std::path::Path) -> bool {
        if !safe_tripwire_directory(dir) {
            return false;
        }
        let path = dir.join(Self::FILE);
        if !regular_tripwire_file(&path) {
            return false;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return false;
        };
        match text.trim().parse::<u32>() {
            Ok(pid) => pid == std::process::id() || !alive(pid),
            // A mark with no process in it was left by a death.
            Err(_) => true,
        }
    }
}

impl Drop for Tripwire {
    fn drop(&mut self) {
        if self.armed
            && self.path.parent().is_some_and(safe_tripwire_directory)
            && regular_tripwire_file(&self.path)
        {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Whether process `pid` is running.
#[cfg(unix)]
fn alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 sends nothing; it only asks whether `pid` could be
    // signalled, and touches no memory of ours.
    let answer = unsafe { libc::kill(pid, 0) };
    answer == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether process `pid` is running.
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // SAFETY: a handle opened here, read once and closed once; a null one
    // (no such process, or one we may not open) is never used.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return false;
        }
        let mut code = 0u32;
        let read = GetExitCodeProcess(process, &mut code);
        CloseHandle(process);
        read != 0 && code == STILL_ACTIVE as u32
    }
}

#[cfg(not(any(unix, windows)))]
fn alive(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_left_by_a_running_process_is_not_a_death() {
        let dir =
            std::env::temp_dir().join(format!("concat-tripwire-alive-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // pid 1 is always running on a unix.
        if cfg!(unix) {
            std::fs::write(dir.join("running"), "1").expect("writes");
            assert!(!Tripwire::tripped(&dir), "a live process's mark");
        }
        std::fs::write(dir.join("running"), "not a pid").expect("writes");
        assert!(Tripwire::tripped(&dir), "a mark with no process in it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn tripwire_refuses_a_symlinked_job_directory() {
        use std::os::unix::fs::symlink;
        let parent = std::env::temp_dir().join(format!("concat-tripwire-link-parent-{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("concat-tripwire-link-outside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&parent).expect("parent");
        std::fs::create_dir_all(&outside).expect("outside");
        let sentinel = outside.join("running");
        std::fs::write(&sentinel, b"keep").expect("sentinel");
        let linked = parent.join("cache");
        symlink(&outside, &linked).expect("cache symlink");
        let wire = Tripwire::arm(&linked);
        assert!(!wire.armed, "no marker is created through a linked directory");
        assert!(!Tripwire::tripped(&linked));
        drop(wire);
        assert_eq!(std::fs::read(&sentinel).expect("sentinel remains"), b"keep");
        let _ = std::fs::remove_dir_all(&parent);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[cfg(unix)]
    #[test]
    fn tripwire_does_not_follow_a_symlinked_marker() {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir().join(format!("concat-tripwire-link-marker-{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("concat-tripwire-link-victim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::create_dir_all(&outside).expect("outside");
        let victim = outside.join("victim");
        std::fs::write(&victim, b"keep").expect("victim");
        symlink(&victim, dir.join("running")).expect("marker symlink");
        assert!(!Tripwire::tripped(&dir), "linked marker is ignored");
        let wire = Tripwire::arm(&dir);
        assert!(!wire.armed, "existing linked marker is not replaced");
        drop(wire);
        assert_eq!(std::fs::read(&victim).expect("victim remains"), b"keep");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn a_tripwire_is_left_only_by_a_job_that_never_ended() {
        let dir = std::env::temp_dir().join(format!("concat-tripwire-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        {
            let _wire = Tripwire::arm(&dir);
            assert!(Tripwire::tripped(&dir), "marked while it runs");
        }
        assert!(!Tripwire::tripped(&dir), "cleared when it ends");
        // A process that dies inside the job runs no destructor.
        std::mem::forget(Tripwire::arm(&dir));
        assert!(Tripwire::tripped(&dir), "left by a job that never ended");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_a_second_concurrent_job() {
        let flight = Arc::new(SingleFlight::new());
        let job = flight.begin("export").expect("first begin");
        assert!(flight.is_busy());
        match flight.begin("export") {
            Err(error) => assert!(error.contains("already running")),
            Ok(_) => panic!("second begin must be refused"),
        }
        drop(job);
        assert!(!flight.is_busy());
        assert!(flight.begin("export").is_ok(), "slot frees on drop");
    }

    #[test]
    fn cancel_reaches_only_the_running_job() {
        let flight = Arc::new(SingleFlight::new());
        let first = flight.begin("export").expect("begin");
        flight.cancel();
        assert!(first.cancelled());

        drop(first);
        // A new job starts with a fresh, uncancelled flag: the earlier cancel
        // cannot leak forward, and starting fresh cannot un-cancel anyone.
        let second = flight.begin("export").expect("begin again");
        assert!(!second.cancelled());
    }

    #[test]
    fn cancel_when_idle_is_a_no_op() {
        let flight = Arc::new(SingleFlight::new());
        flight.cancel();
        assert!(flight.begin("export").is_ok());
    }
}
