// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Saving and closing a project through the API when the disk refuses the
//! write: the edit stays in the session, the folder stays held, and a later
//! try lands it.

use super::*;

/// An API with its own scratch config and data folders, and a sink that
/// drops events.
fn scratch_api() -> (Api, tempfile::TempDir) {
    let scratch = tempfile::tempdir().expect("scratch");
    let dirs = AppDirs {
        config: scratch.path().join("config"),
        data: scratch.path().join("data"),
    };
    let api = Api::with_dirs(dirs, Arc::new(|_event: Event| {}));
    (api, scratch)
}

fn answered(response: Response) -> Reply {
    match response {
        Response::Result(reply) => reply,
        Response::Error(error) => panic!("refused: {error}"),
    }
}

fn refused(response: Response) -> bool {
    matches!(response, Response::Error(_))
}

/// A new project called `name`, open in `api`; its folder.
fn new_project(api: &mut Api, scratch: &tempfile::TempDir, name: &str) -> String {
    answered(api.dispatch(Request::ProjectCreate {
        location: scratch.path().to_string_lossy().into_owned(),
        name: name.to_owned(),
        video: None,
    }));
    scratch.path().join(name).to_string_lossy().into_owned()
}

fn add_track(api: &mut Api, path: &str) {
    answered(api.dispatch(Request::EditApply {
        path: path.to_owned(),
        command: Box::new(Command::AddTrack { bottom: false }),
    }));
}

fn tracks_open(api: &mut Api, path: &str) -> usize {
    match answered(api.dispatch(Request::ProjectGet {
        path: path.to_owned(),
    })) {
        Reply::View(view) => lanes(&view.document().expect("the view carries the document")),
        _ => panic!("not a view"),
    }
}

/// How many lanes the timeline showing has.
fn lanes(document: &Model) -> usize {
    let showing = document.view.showing.expect("a timeline shows");
    document.lanes.index().of(showing).count()
}

/// What is on disk of the project: its manifest and its document.
fn on_disk(path: &str) -> (Vec<u8>, Vec<u8>) {
    let folder = Path::new(path);
    (
        std::fs::read(projects::manifest_path(folder)).expect("the manifest"),
        std::fs::read(concat_host::session::document_path(folder)).expect("the document"),
    )
}

/// Puts a directory where the manifest goes, so a save cannot land.
fn block(path: &str) {
    let manifest = projects::manifest_path(Path::new(path));
    if manifest.is_file() {
        std::fs::remove_file(&manifest).expect("moves the manifest away");
    }
    std::fs::create_dir(&manifest).expect("blocks the manifest");
}

fn unblock(path: &str) {
    std::fs::remove_dir(Path::new(path).join("concat.json")).expect("clears the block");
}

#[cfg(unix)]
#[test]
fn opening_through_an_in_root_symlink_adopts_the_canonical_project_path() {
    use std::os::unix::fs::symlink;

    let (mut api, scratch) = scratch_api();
    let allowed = scratch.path().join("allowed");
    std::fs::create_dir_all(&allowed).expect("allowed root");
    let info = projects::create(
        &allowed.to_string_lossy(),
        "Canonical",
        1280,
        720,
        25,
        1,
        [0, 0, 0, 255],
    )
    .expect("project");
    let canonical = Path::new(&info.path).canonicalize().expect("canonical path");
    let alias = scratch.path().join("project-alias");
    symlink(&info.path, &alias).expect("symlink alias");
    api.restrict_writes_to(vec![allowed]);

    api.open(&alias.to_string_lossy()).expect("opens through alias");

    let canonical_text = canonical.to_string_lossy().into_owned();
    assert_eq!(api.sessions.len(), 1);
    let session = api.sessions.get(&key_of(&canonical_text)).expect("canonical session");
    assert_eq!(session.path(), canonical_text.as_str());
    assert_eq!(api.open.holder(&canonical_text), Some(Holder::Api));
}

#[cfg(unix)]
#[test]
fn creating_through_an_in_root_symlink_uses_the_canonical_location() {
    use std::os::unix::fs::symlink;

    let (mut api, scratch) = scratch_api();
    let allowed = scratch.path().join("allowed");
    let real = allowed.join("real");
    std::fs::create_dir_all(&real).expect("real location");
    let alias = scratch.path().join("location-alias");
    symlink(&real, &alias).expect("location alias");
    api.restrict_writes_to(vec![allowed]);

    answered(api.dispatch(Request::ProjectCreate {
        location: alias.to_string_lossy().into_owned(),
        name: "Made".to_owned(),
        video: None,
    }));

    let canonical = real.join("Made").canonicalize().expect("canonical project");
    let canonical_text = canonical.to_string_lossy().into_owned();
    let session = api.sessions.get(&key_of(&canonical_text)).expect("session");
    assert_eq!(session.path(), canonical_text.as_str());
    assert_eq!(api.open.holder(&canonical_text), Some(Holder::Api));
}

#[test]
fn a_save_the_disk_refuses_keeps_the_edit_and_a_later_save_lands() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "Refused");
    let before = tracks_open(&mut api, &path);
    add_track(&mut api, &path);

    block(&path);
    assert!(refused(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    })));
    assert_eq!(
        tracks_open(&mut api, &path),
        before + 1,
        "the edit is still held"
    );

    unblock(&path);
    answered(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    }));
    // Read back by a session of its own, as the next open would.
    let probe = Session::open_info(&projects::open(&path).expect("settings")).expect("opens");
    assert_eq!(lanes(&probe.document()), before + 1);
}

#[test]
fn a_close_whose_save_fails_keeps_the_project_open_and_held() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "Kept");
    let before = tracks_open(&mut api, &path);
    add_track(&mut api, &path);

    block(&path);
    assert!(refused(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    })));
    assert_eq!(
        tracks_open(&mut api, &path),
        before + 1,
        "still open, edit and all"
    );
    assert_eq!(api.open.holder(&path), Some(Holder::Api), "still held");

    unblock(&path);
    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));
    assert_eq!(api.open.holder(&path), None, "let go once saved");
    assert!(refused(
        api.dispatch(Request::ProjectGet { path: path.clone() })
    ));

    answered(api.dispatch(Request::ProjectOpen { path: path.clone() }));
    assert_eq!(
        tracks_open(&mut api, &path),
        before + 1,
        "the edit reached the disk"
    );
}

#[test]
fn a_close_without_saving_drops_the_edit_and_lets_the_folder_go() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "Dropped");
    let before = tracks_open(&mut api, &path);
    answered(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    }));
    let saved = on_disk(&path);
    add_track(&mut api, &path);

    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: false,
    }));
    assert_eq!(api.open.holder(&path), None);
    assert!(
        !Path::new(&path).join(lock::FILE).exists(),
        "the lock file goes with the session"
    );
    assert!(on_disk(&path) == saved, "nothing was written");

    answered(api.dispatch(Request::ProjectOpen { path: path.clone() }));
    assert_eq!(tracks_open(&mut api, &path), before);
}

/// A socket-style API must not open a project outside its configured
/// write roots. Reads may eventually get a separate policy, but opening
/// currently acquires a project lock and creates a writable session.
#[test]
fn opening_a_project_outside_write_roots_is_refused() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "OutsideOpen");
    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    api.restrict_writes_to(vec![allowed]);

    assert!(
        refused(api.dispatch(Request::ProjectOpen { path: path.clone() })),
        "opening an outside project must be refused before a lock/session is acquired"
    );
    assert_eq!(api.open.holder(&path), None, "no outside lock is held");
    assert!(
        !Path::new(&path).join(lock::FILE).exists(),
        "a refused open must not leave a lock file outside the root"
    );
}

/// Save and close(save=true) are disk mutation boundaries. A project
/// opened before roots are tightened must not retain a way around them.
#[test]
fn save_and_close_save_outside_write_roots_are_refused() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "OutsideSave");
    let before = tracks_open(&mut api, &path);
    add_track(&mut api, &path);

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    api.restrict_writes_to(vec![allowed]);

    assert!(
        refused(api.dispatch(Request::ProjectSave {
            path: path.clone(),
            name: None,
        })),
        "save must re-check the target against current write roots"
    );
    assert_eq!(tracks_open(&mut api, &path), before + 1, "edit stays in session");
    assert!(
        refused(api.dispatch(Request::ProjectClose {
            path: path.clone(),
            save: true,
        })),
        "close(save=true) must not bypass the same write guard"
    );
    assert_eq!(api.open.holder(&path), Some(Holder::Api), "failed close keeps claim");
    assert_eq!(tracks_open(&mut api, &path), before + 1);
}

#[test]
fn restricted_api_can_create_open_save_and_close_inside_its_root() {
    let (mut api, scratch) = scratch_api();
    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    api.restrict_writes_to(vec![allowed.clone()]);

    answered(api.dispatch(Request::ProjectCreate {
        location: allowed.to_string_lossy().into_owned(),
        name: "Inside".to_owned(),
        video: None,
    }));
    let path = allowed.join("Inside").to_string_lossy().into_owned();
    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));
    answered(api.dispatch(Request::ProjectOpen { path: path.clone() }));
    add_track(&mut api, &path);
    answered(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    }));
    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));
    assert_eq!(api.open.holder(&path), None);
}

#[cfg(unix)]
#[test]
fn a_symlink_inside_the_root_cannot_open_a_project_outside_it() {
    use std::os::unix::fs::symlink;

    let (mut api, scratch) = scratch_api();
    let outside = new_project(&mut api, &scratch, "SymlinkTarget");
    answered(api.dispatch(Request::ProjectClose {
        path: outside.clone(),
        save: true,
    }));

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    let alias = allowed.join("alias");
    symlink(&outside, &alias).expect("symlink alias");
    api.restrict_writes_to(vec![allowed]);

    assert!(
        refused(api.dispatch(Request::ProjectOpen {
            path: alias.to_string_lossy().into_owned(),
        })),
        "canonical target is outside the allowed root"
    );
    assert_eq!(api.open.holder(&outside), None);
}

#[test]
fn an_empty_write_root_is_normalized_to_the_current_directory() {
    let (mut api, _scratch) = scratch_api();
    let cwd = std::env::current_dir()
        .expect("current directory")
        .canonicalize()
        .expect("canonical current directory");

    api.restrict_writes_to(vec![PathBuf::new()]);

    assert_eq!(api.roots(), &[cwd.clone()]);
    assert!(
        api.roots().iter().all(|root| !root.as_os_str().is_empty()),
        "an empty path must never become an unrestricted prefix"
    );
    if let Some(parent) = cwd.parent() {
        let outside = parent.join("concat-audit-outside").to_string_lossy().into_owned();
        assert!(
            api.writable(&outside).is_err(),
            "normalizing an empty root must not allow paths outside the current directory"
        );
    };
}

#[test]
fn a_relative_nonexistent_write_root_is_resolved_from_the_current_directory() {
    let (mut api, _scratch) = scratch_api();
    let cwd = std::env::current_dir()
        .expect("current directory")
        .canonicalize()
        .expect("canonical current directory");
    let relative = PathBuf::from(".concat-audit-root-that-does-not-exist");

    api.restrict_writes_to(vec![relative]);

    assert!(api.roots()[0].is_absolute());
    assert!(api.roots()[0].starts_with(cwd));
}
