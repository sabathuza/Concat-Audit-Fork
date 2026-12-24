// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The user's own sound library: the Audio page's Mine shelf.
//!
//! A sound brought in here is copied into `<library>/audio/` (see
//! [`AppDirs::library`]), so it is there in every project and survives the
//! original being moved or deleted. Beside the copies is `library.json`,
//! the index: each sound's name, its file, how long it is and a small
//! envelope of it - sixty-four bars, read once at import - so the shelf
//! draws every card without decoding anything when it opens.
//!
//! Beside them, Concat's own sounds: a manifest read from the assets
//! repository when the shelf is first asked for, and each sound fetched
//! on first use into `<data>/sounds/`, checked against its digest; see
//! `docs/AUDIO_LIBRARY.md`.
//!
//! Nothing here touches a project. A sound put on the timeline is copied
//! again into that project's own folder by the window, so a project never
//! points into the library and removing a sound from it breaks nothing.

use std::path::{Path, PathBuf};

use concat_core::Halt;
use serde::{Deserialize, Serialize};

use crate::AppDirs;

/// True only for a regular file entry, never a symlink or reparse point.
fn is_regular_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(path) else { return false };
    if !metadata.is_file() || metadata.file_type().is_symlink() { return false; }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 { return false; }
    }
    true
}

/// True only for an ordinary directory entry, not a symlink or reparse point.
fn is_real_directory(path: &Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(path) else { return false };
    if !metadata.is_dir() || metadata.file_type().is_symlink() { return false; }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 { return false; }
    }
    true
}

/// Creates the user's sound-library root without following its final component.
fn ensure_library_directory(dir: &Path) -> Result<(), String> {
    if is_real_directory(dir) { return Ok(()); }
    match std::fs::symlink_metadata(dir) {
        Ok(_) => return Err(format!("refusing non-directory sound library {}", dir.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("could not inspect sound library {}: {error}", dir.display())),
    }
    let parent = dir.parent().ok_or_else(|| format!("invalid sound library path {}", dir.display()))?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    std::fs::create_dir(dir)
        .or_else(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists && is_real_directory(dir) { Ok(()) } else { Err(error) }
        })
        .map_err(|error| format!("could not create sound library {}: {error}", dir.display()))?;
    if !is_real_directory(dir) { return Err(format!("refusing non-directory sound library {}", dir.display())); }
    Ok(())
}

/// How many bars a card's envelope has.
pub const BARS: usize = 64;

/// The extensions the library takes: sound files, the way the bin's
/// import names them. A video's soundtrack is not a library sound.
pub const EXTENSIONS: [&str; 9] = [
    "mp3", "wav", "aac", "m4a", "flac", "ogg", "opus", "aif", "aiff",
];

/// One sound in the library.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sound {
    /// Stable for as long as the sound is in the library; what a drag
    /// carries and what the index is keyed by.
    pub id: String,
    /// What the card says: the file's name without its extension, at
    /// first.
    pub name: String,
    /// The copy's file name inside the library folder.
    pub file: String,
    /// Seconds.
    pub duration: f64,
    /// A shelf of the user's choosing; empty for none. Kept for the day
    /// the shelf offers categories of one's own.
    #[serde(default)]
    pub category: String,
    /// The envelope: [`BARS`] peaks, each `0..=1`, quantised to hundredths.
    #[serde(default)]
    pub bars: Vec<f32>,
    /// When it came in, as Unix seconds: the shelf's order, newest first.
    #[serde(default)]
    pub added: u64,
}

/// The index on disk.
#[derive(Serialize, Deserialize, Default)]
struct Index {
    #[serde(default)]
    sounds: Vec<Sound>,
}

/// The library: its folder and what is in it.
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// The folder: the copies and the index beside them.
    pub dir: PathBuf,
    /// Newest first.
    pub sounds: Vec<Sound>,
}

impl Library {
    /// Where the library lives on this machine.
    pub fn dir_in(dirs: &AppDirs) -> PathBuf {
        dirs.library().join("audio")
    }

    /// The library as the index has it. A missing or unreadable index is
    /// an empty library, and a sound whose copy has gone is left out.
    pub fn open(dirs: &AppDirs) -> Library {
        Library::at(Self::dir_in(dirs))
    }

    /// The library in `dir`; see [`Library::open`].
    pub fn at(dir: PathBuf) -> Library {
        if !is_real_directory(&dir) {
            return Library { dir, sounds: Vec::new() };
        }
        let index_path = dir.join("library.json");
        let index: Index = if is_regular_file(&index_path) {
            std::fs::read(&index_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default()
        } else {
            Index::default()
        };
        let sounds = index
            .sounds
            .into_iter()
            .filter(|sound| is_plain_name(&sound.file) && is_regular_file(&dir.join(&sound.file)))
            .collect();
        Library { dir, sounds }
    }

    /// The copy of `sound` on disk.
    pub fn path_of(&self, sound: &Sound) -> PathBuf {
        self.dir.join(&sound.file)
    }

    /// The sound by its id.
    pub fn get(&self, id: &str) -> Option<&Sound> {
        self.sounds.iter().find(|sound| sound.id == id)
    }

    /// Writes the index, through a temporary file and a rename, so a crash
    /// mid-write leaves the last one whole.
    fn save(&self) -> Result<(), String> {
        ensure_library_directory(&self.dir)?;
        let index = Index {
            sounds: self.sounds.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&index).map_err(|error| error.to_string())?;
        let path = self.dir.join("library.json");
        crate::projects::write_bytes_whole(&path, &bytes)
            .map_err(|error| format!("could not write {}: {error}", path.display()))
    }

    /// Takes in a sound [`prepare`] made, and writes the index.
    pub fn add(&mut self, sound: Sound) -> Result<(), String> {
        self.sounds.retain(|held| held.id != sound.id);
        self.sounds.insert(0, sound);
        self.save()
    }

    /// Deletes the copy and forgets the sound. A copy already gone is not
    /// an error: what the person asked for is that it be gone.
    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let Some(at) = self.sounds.iter().position(|sound| sound.id == id) else {
            return Ok(());
        };
        if !is_real_directory(&self.dir) {
            return Err(format!("refusing non-directory sound library {}", self.dir.display()));
        }
        let sound = self.sounds.remove(at);
        let path = self.path_of(&sound);
        match std::fs::symlink_metadata(&path) {
            Ok(_) if is_regular_file(&path) => {
                if let Err(error) = std::fs::remove_file(&path) {
                    self.sounds.insert(at, sound);
                    return Err(format!("could not delete {}: {error}", path.display()));
                }
            }
            Ok(metadata) if metadata.file_type().is_symlink() => {
                self.sounds.insert(at, sound);
                return Err(format!("refusing linked sound {}", path.display()));
            }
            Ok(_) => {
                self.sounds.insert(at, sound);
                return Err(format!("refusing non-file sound {}", path.display()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                self.sounds.insert(at, sound);
                return Err(format!("could not inspect {}: {error}", path.display()));
            }
        }
        self.save()
    }
}

/// Whether a path is a sound the library takes, by its extension.
pub fn is_sound(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// A file name with nothing in it that could walk out of a folder.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && Path::new(name).file_name().is_some_and(|file| file == name)
}

/// Copies `source` into the library folder `dir` and reads what its card
/// needs: how long it is, and its envelope. Slow - a decode of the whole
/// file - so a worker's; [`Library::add`] then takes the result in on the
/// window's thread.
///
/// The copy keeps the file's own name, numbered when the folder already
/// has one by it, and a file that is not sound is refused before anything
/// is copied.
pub fn prepare(dir: &Path, source: &Path) -> Result<Sound, String> {
    if !is_sound(source) {
        return Err(format!("{} is not a sound file", source.display()));
    }
    let summary = crate::media::probe(&source.to_string_lossy())?;
    if summary.audio.is_none() {
        return Err(format!("{} has no sound in it", source.display()));
    }
    ensure_library_directory(dir)?;
    let stem = source
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Sound".to_owned());
    let extension = source
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let file = free_name(dir, &stem, &extension);
    let target = dir.join(&file);
    let mut created_target = false;
    let copied = (|| {
        use std::io::Write;
        let mut input = std::fs::File::open(source)
            .map_err(|error| format!("could not read {}: {error}", source.display()))?;
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|error| format!("could not reserve {}: {error}", target.display()))?;
        created_target = true;
        std::io::copy(&mut input, &mut output)
            .and_then(|_| output.flush())
            .map_err(|error| format!("could not copy {}: {error}", source.display()))
    })();
    if let Err(error) = copied {
        if created_target {
            let _ = std::fs::remove_file(&target);
        }
        return Err(error);
    }
    let duration = summary.duration.unwrap_or(0.0);
    let bars = envelope(&target, duration).unwrap_or_default();
    let added = now();
    Ok(Sound {
        id: format!(
            "{:012x}",
            crate::media::fnv1a(format!("{file}|{added}").as_bytes()) & 0xffff_ffff_ffff
        ),
        name: stem,
        file,
        duration,
        category: String::new(),
        bars,
        added,
    })
}

/// `stem.extension` in `dir`, or `stem 2.extension` and on, whichever is
/// free, with anything that could not be a plain file name taken out.
fn free_name(dir: &Path, stem: &str, extension: &str) -> String {
    let clean: String = stem
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_matches('.');
    let clean = if clean.is_empty() { "Sound" } else { clean };
    let named = |n: u32| {
        let stem = if n == 1 {
            clean.to_owned()
        } else {
            format!("{clean} {n}")
        };
        if extension.is_empty() {
            stem
        } else {
            format!("{stem}.{extension}")
        }
    };
    (1..)
        .map(named)
        .find(|name| {
            name != "library.json"
                && matches!(
                    std::fs::symlink_metadata(dir.join(name)),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound
                )
        })
        .unwrap_or_else(|| "Sound".to_owned())
}

/// The envelope a card draws: [`BARS`] peaks across the whole file.
pub fn envelope(path: &Path, duration: f64) -> Option<Vec<f32>> {
    // A hundred buckets a second is plenty for sixty-four bars, and a
    // tenth of the work of the timeline's resolution.
    let peaks = concat_media::peaks::extract(path, 100, None).ok()?;
    let span = if duration > 0.0 {
        duration as f32
    } else {
        peaks.len() as f32 / peaks.buckets_per_second.max(1.0)
    };
    if span <= 0.0 {
        return None;
    }
    let pitch = span / BARS as f32;
    Some(
        (0..BARS)
            .map(|bar| {
                let (low, high) = peaks.extremes(bar as f32 * pitch, (bar + 1) as f32 * pitch);
                (high.max(-low).clamp(0.0, 1.0) * 100.0).round() / 100.0
            })
            .collect(),
    )
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

// ── Concat's own sounds ─────────────────────────────────────────────────

/// The Concat shelf's manifest, as `concatapp/assets/audio/manifest.json`
/// has it; the schema is `docs/AUDIO_LIBRARY.md`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Catalogue {
    /// The format: 1.
    #[serde(default)]
    pub version: u32,
    /// The sounds, in the order the shelf shows them.
    #[serde(default)]
    pub sounds: Vec<Listed>,
}

/// One sound of Concat's.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Listed {
    /// Stable for ever: `[a-z0-9-]`.
    pub id: String,
    /// What the row shows.
    pub name: String,
    /// Whoosh, Impact, Riser, Ambience or Music.
    #[serde(default)]
    pub category: String,
    /// The file's name in the repository's `audio/` folder.
    pub file: String,
    /// Seconds.
    #[serde(default)]
    pub duration: f64,
    /// Its size, for the progress bar; 0 when not given.
    #[serde(default)]
    pub bytes: u64,
    /// CC0-1.0, and nothing else is shown.
    #[serde(default)]
    pub license: String,
    /// Where it was found.
    #[serde(default)]
    pub source: String,
    /// Who made it, when known.
    #[serde(default)]
    pub author: String,
    /// Lowercase hex: what the download must match.
    #[serde(default)]
    pub sha256: String,
}

impl Listed {
    /// Whether the entry can be offered: a plain file name, an id of the
    /// shape the cache keys on, a digest to check against, and CC0.
    pub fn is_offered(&self) -> bool {
        let license = self.license.to_ascii_uppercase();
        !self.id.is_empty()
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && is_plain_name(&self.file)
            && self.sha256.len() == 64
            && self.sha256.chars().all(|c| c.is_ascii_hexdigit())
            && (license == "CC0" || license == "CC0-1.0")
    }
}

impl Catalogue {
    /// Read from the manifest's bytes, keeping only the entries that can be
    /// offered.
    pub fn parse(bytes: &[u8]) -> Result<Catalogue, String> {
        let mut catalogue: Catalogue = serde_json::from_slice(bytes)
            .map_err(|error| format!("the sound list is not readable: {error}"))?;
        catalogue.sounds.retain(Listed::is_offered);
        for sound in &mut catalogue.sounds {
            sound.sha256.make_ascii_lowercase();
        }
        Ok(catalogue)
    }

    /// The sound by its id.
    pub fn get(&self, id: &str) -> Option<&Listed> {
        self.sounds.iter().find(|sound| sound.id == id)
    }
}

/// Where Concat's sounds and their manifest are cached: `<data>/sounds/`.
pub fn cache_dir(dirs: &AppDirs) -> PathBuf {
    dirs.data.join("sounds")
}

/// Creates the downloaded-sound cache without following its final component.
fn ensure_sound_cache_directory(dir: &Path) -> Result<(), String> {
    if is_real_directory(dir) { return Ok(()); }
    match std::fs::symlink_metadata(dir) {
        Ok(_) => return Err(format!("refusing non-directory sound cache {}", dir.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("could not inspect sound cache {}: {error}", dir.display())),
    }
    let parent = dir.parent().ok_or_else(|| format!("invalid sound cache path {}", dir.display()))?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    std::fs::create_dir(dir)
        .or_else(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists && is_real_directory(dir) { Ok(()) } else { Err(error) }
        })
        .map_err(|error| format!("could not create sound cache {}: {error}", dir.display()))?;
    if !is_real_directory(dir) { return Err(format!("refusing non-directory sound cache {}", dir.display())); }
    Ok(())
}

/// The manifest as last fetched, when it has been.
pub fn cached_catalogue(dirs: &AppDirs) -> Option<Catalogue> {
    let dir = cache_dir(dirs);
    if !is_real_directory(&dir) { return None; }
    let manifest = dir.join("manifest.json");
    if !is_regular_file(&manifest) { return None; }
    let bytes = std::fs::read(manifest).ok()?;
    Catalogue::parse(&bytes).ok()
}

/// Fetches the manifest, and keeps it for the sessions after. `Ok(None)`
/// when there is none yet - the repository answers 404 until the pack is
/// published - which the shelf says as "coming soon" rather than as an
/// error.
pub fn fetch_catalogue(dirs: &AppDirs) -> Result<Option<Catalogue>, String> {
    use std::io::Read;
    let response = match crate::net::get(
        crate::models::SOUNDS_MANIFEST,
        std::time::Duration::from_secs(15),
        std::time::Duration::from_secs(30),
        crate::net::Trust::Shipped,
        &|request| request,
    ) {
        Ok(response) => response,
        Err(failure) if matches!(failure.error, ureq::Error::Status(404, _)) => return Ok(None),
        Err(failure) => {
            return Err(format!(
                "the sound list did not answer: {}: {failure}",
                failure.cause.describe()
            ));
        }
    };
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(4 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("the sound list did not arrive: {error}"))?;
    let catalogue = Catalogue::parse(&bytes)?;
    let dir = cache_dir(dirs);
    if ensure_sound_cache_directory(&dir).is_ok() {
        let _ = crate::projects::write_bytes_whole(&dir.join("manifest.json"), &bytes);
    }
    Ok(Some(catalogue))
}

/// Where `sound` is kept once downloaded: its digest's head in the name,
/// so new bytes under the same name are a new file.
pub fn cached_file(dirs: &AppDirs, sound: &Listed) -> PathBuf {
    cache_dir(dirs).join(format!("{}-{}", &sound.sha256[..12], sound.file))
}

/// Returns true only for a regular cached file whose bytes match the catalogue digest.
/// Symlinks are unlinked (never read through); invalid regular files are discarded.
fn accept_cached_sound(target: &Path, sha256: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(target) {
        Ok(_) if is_regular_file(target) => {
            if crate::models::verify(target, sha256).is_ok() {
                Ok(true)
            } else {
                std::fs::remove_file(target)
                    .map_err(|error| format!("could not remove invalid cached sound {}: {error}", target.display()))?;
                Ok(false)
            }
        }
        Ok(metadata) if metadata.file_type().is_symlink() => {
            std::fs::remove_file(target)
                .map_err(|error| format!("could not remove linked cached sound {}: {error}", target.display()))?;
            Ok(false)
        }
        Ok(_) => Err(format!("refusing non-file cached sound {}", target.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("could not inspect cached sound {}: {error}", target.display())),
    }
}

/// Downloads `sound` into the cache from the mirror, then the repository,
/// and checks it against its digest; a file that does not match is
/// deleted. Returns where it is. Blocks: a worker's.
pub fn fetch_sound(
    dirs: &AppDirs,
    sound: &Listed,
    cancel: &std::sync::atomic::AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, Halt> {
    let dir = cache_dir(dirs);
    ensure_sound_cache_directory(&dir).map_err(Halt::Failed)?;
    let target = cached_file(dirs, sound);
    if accept_cached_sound(&target, &sound.sha256).map_err(Halt::Failed)? {
        return Ok(target);
    }
    let partial = target.with_extension("partial");
    let mut last = String::new();
    for url in crate::models::sound_sources(&sound.file) {
        match crate::models::download(&url, &partial, sound.bytes, cancel, progress) {
            Ok(_) => match crate::models::verify(&partial, &sound.sha256) {
                Ok(()) => {
                    std::fs::rename(&partial, &target)
                        .map_err(|error| format!("could not keep {}: {error}", target.display()))?;
                    return Ok(target);
                }
                Err(error) => {
                    let _ = std::fs::remove_file(&partial);
                    last = error;
                }
            },
            Err(Halt::Cancelled) => return Err(Halt::Cancelled),
            Err(Halt::Failed(error)) => last = error,
        }
    }
    Err(Halt::Failed(last))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("concat-sounds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_name_is_numbered_rather_than_overwritten() {
        let dir = scratch("names");
        assert_eq!(free_name(&dir, "Whoosh", "wav"), "Whoosh.wav");
        std::fs::write(dir.join("Whoosh.wav"), b"x").unwrap();
        assert_eq!(free_name(&dir, "Whoosh", "wav"), "Whoosh 2.wav");
        assert_eq!(free_name(&dir, "../up", "wav"), "_up.wav");
        assert_eq!(free_name(&dir, "  ", "mp3"), "Sound.mp3");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn user_sound_library_refuses_a_symlinked_root_for_read_write_and_delete() {
        use std::os::unix::fs::symlink;
        let base = scratch("root-link");
        let outside = base.join("outside");
        std::fs::create_dir(&outside).expect("outside");
        let victim = outside.join("keep.wav");
        std::fs::write(&victim, b"keep").expect("victim");
        let root = base.join("audio");
        symlink(&outside, &root).expect("audio symlink");

        assert!(Library::at(root.clone()).sounds.is_empty());
        let mut library = Library { dir: root.clone(), sounds: Vec::new() };
        assert!(library.add(Sound {
            id: "x".into(), name: "x".into(), file: "x.wav".into(),
            duration: 1.0, category: String::new(), bars: vec![], added: 1,
        }).is_err());
        let mut forged = Library {
            dir: root.clone(),
            sounds: vec![Sound {
                id: "external".into(), name: "external".into(), file: "keep.wav".into(),
                duration: 1.0, category: String::new(), bars: vec![], added: 1,
            }],
        };
        assert!(forged.remove("external").is_err());
        assert_eq!(std::fs::read(&victim).expect("outside file remains"), b"keep");
        assert!(root.symlink_metadata().expect("link").file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn saving_the_sound_index_does_not_follow_a_partial_symlink() {
        use std::os::unix::fs::symlink;
        let base = scratch("partial-link");
        let outside = base.join("outside");
        std::fs::create_dir(&outside).expect("outside");
        let victim = outside.join("victim");
        std::fs::write(&victim, b"keep").expect("victim");
        let mut library = Library::at(base.clone());
        let partial = base.join("library.json.partial");
        symlink(&victim, &partial).expect("partial symlink");
        library.sounds.push(Sound {
            id: "x".into(), name: "x".into(), file: "x.wav".into(),
            duration: 1.0, category: String::new(), bars: vec![], added: 1,
        });
        library.save().expect("atomic index replacement");
        assert_eq!(std::fs::read(&victim).expect("victim remains"), b"keep");
        assert!(partial.symlink_metadata().expect("partial link").file_type().is_symlink());
        assert!(is_regular_file(&base.join("library.json")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn free_name_treats_dangling_symlinks_as_occupied() {
        use std::os::unix::fs::symlink;
        let dir = scratch("dangling-name");
        symlink(dir.join("missing-target"), dir.join("Whoosh.wav")).expect("dangling symlink");
        assert_eq!(free_name(&dir, "Whoosh", "wav"), "Whoosh 2.wav");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn cached_sound_rejects_symlink_without_reading_its_target() {
        use std::os::unix::fs::symlink;
        let base = scratch("cached-sound-link");
        let outside = base.join("victim.wav");
        std::fs::write(&outside, b"external sound").expect("victim");
        let cached = base.join("cached.wav");
        symlink(&outside, &cached).expect("cache symlink");
        assert!(!accept_cached_sound(&cached, &"0".repeat(64)).expect("reject link"));
        assert_eq!(std::fs::read(&outside).expect("victim remains"), b"external sound");
        assert!(std::fs::symlink_metadata(&cached).is_err(), "only the link entry is removed");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn downloaded_sound_cache_refuses_symlinked_root_and_manifest() {
        use std::os::unix::fs::symlink;
        let base = scratch("download-cache-link");
        let dirs = AppDirs::under(&base);
        let outside = base.join("outside");
        std::fs::create_dir(&outside).expect("outside");
        let manifest_bytes = br#"{"version":1,"sounds":[]}"#;
        std::fs::write(outside.join("manifest.json"), manifest_bytes).expect("manifest");
        let cache = cache_dir(&dirs);
        symlink(&outside, &cache).expect("cache symlink");
        assert!(cached_catalogue(&dirs).is_none());
        assert!(ensure_sound_cache_directory(&cache).is_err());
        std::fs::remove_file(&cache).expect("remove cache link");
        std::fs::create_dir(&cache).expect("real cache");
        let victim = outside.join("victim.json");
        std::fs::write(&victim, manifest_bytes).expect("victim");
        symlink(&victim, cache.join("manifest.json")).expect("manifest symlink");
        assert!(cached_catalogue(&dirs).is_none());
        assert_eq!(std::fs::read(&victim).expect("victim remains"), manifest_bytes);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn only_sound_files_are_taken() {
        assert!(is_sound(Path::new("/a/Rain.WAV")));
        assert!(is_sound(Path::new("b.m4a")));
        assert!(!is_sound(Path::new("clip.mp4")));
        assert!(!is_sound(Path::new("noextension")));
    }

    /// The index keeps what is added, newest first, survives a reopen, and
    /// forgets a sound whose copy has gone; a removal deletes the copy.
    #[test]
    fn the_index_round_trips_and_a_removal_deletes_the_copy() {
        let dir = scratch("index");
        let mut library = Library::at(dir.clone());
        assert!(library.sounds.is_empty());
        for (id, file) in [("a", "One.wav"), ("b", "Two.wav")] {
            std::fs::write(dir.join(file), b"riff").unwrap();
            library
                .add(Sound {
                    id: id.into(),
                    name: file.trim_end_matches(".wav").into(),
                    file: file.into(),
                    duration: 1.5,
                    category: String::new(),
                    bars: vec![0.5; BARS],
                    added: 1,
                })
                .unwrap();
        }
        let reopened = Library::at(dir.clone());
        assert_eq!(
            reopened
                .sounds
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            ["b", "a"]
        );
        assert_eq!(reopened.get("a").unwrap().bars.len(), BARS);

        std::fs::remove_file(dir.join("Two.wav")).unwrap();
        library.remove("b").unwrap();
        assert!(!dir.join("Two.wav").exists(), "a missing copy is still forgotten");
        std::fs::remove_file(dir.join("One.wav")).unwrap();
        assert!(
            Library::at(dir.clone()).sounds.is_empty(),
            "a missing copy is left out"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Only CC0 entries with a digest and a plain file name are offered.
    #[test]
    fn a_manifest_offers_only_what_it_can_check() {
        let digest = "A".repeat(64);
        let bytes = format!(
            r#"{{"version":1,"sounds":[
                {{"id":"whoosh-1","name":"Whoosh","category":"Whoosh","file":"w.ogg","duration":1.2,"license":"CC0-1.0","source":"s","sha256":"{digest}"}},
                {{"id":"bad","name":"No digest","file":"x.ogg","license":"CC0"}},
                {{"id":"paid","name":"Not CC0","file":"y.ogg","license":"CC-BY-4.0","sha256":"{digest}"}},
                {{"id":"up","name":"Escapes","file":"../z.ogg","license":"CC0","sha256":"{digest}"}}
            ]}}"#
        );
        let catalogue = Catalogue::parse(bytes.as_bytes()).expect("parses");
        assert_eq!(catalogue.sounds.len(), 1);
        let sound = catalogue.get("whoosh-1").unwrap();
        assert_eq!(sound.sha256, "a".repeat(64), "digests compare in lowercase");
        let dirs = AppDirs::under(Path::new("/cache"));
        assert_eq!(
            cached_file(&dirs, sound),
            Path::new("/cache/sounds/aaaaaaaaaaaa-w.ogg")
        );
        assert!(Catalogue::parse(b"not json").is_err());
    }

    /// An index that names a file outside the folder is not believed.
    #[test]
    fn an_index_cannot_point_out_of_the_folder() {
        let dir = scratch("escape");
        std::fs::write(
            dir.join("library.json"),
            br#"{"sounds":[{"id":"x","name":"x","file":"../x.wav","duration":1}]}"#,
        )
        .unwrap();
        assert!(Library::at(dir.clone()).sounds.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
