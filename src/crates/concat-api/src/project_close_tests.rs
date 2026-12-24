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

/// A configured write root also constrains opening a project: open claims
/// the directory and may create a lock file there.
#[test]
fn opening_a_project_outside_write_roots_is_refused_without_a_lock() {
    let (mut creator, scratch) = scratch_api();
    let path = new_project(&mut creator, &scratch, "Outside");
    answered(creator.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    let (mut restricted, _restricted_scratch) = scratch_api();
    restricted.restrict_writes_to(vec![allowed]);

    assert!(refused(restricted.dispatch(Request::ProjectOpen {
        path: path.clone(),
    })));
    assert!(
        !Path::new(&path).join(lock::FILE).exists(),
        "a refused open must not leave a lock file outside the configured roots"
    );
}

/// A project can already be open when an embedder narrows its roots. Save
/// must re-check the destination instead of trusting the earlier open.
#[test]
fn saving_an_already_open_project_outside_new_write_roots_is_refused() {
    let (mut api, scratch) = scratch_api();
    let path = new_project(&mut api, &scratch, "Narrowed");

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    api.restrict_writes_to(vec![allowed]);

    assert!(refused(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    })));
    assert_eq!(
        api.open.holder(&path),
        Some(Holder::Api),
        "failed save keeps the session held"
    );
    assert!(refused(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    })));
    assert_eq!(
        api.open.holder(&path),
        Some(Holder::Api),
        "failed close-save keeps the session held"
    );
}

/// The guard must still permit the normal project lifecycle under an
/// explicitly configured write root.
#[test]
fn a_project_inside_write_roots_can_be_created_opened_saved_and_closed() {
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

    answered(api.dispatch(Request::ProjectSave {
        path: path.clone(),
        name: None,
    }));
    answered(api.dispatch(Request::ProjectClose {
        path: path.clone(),
        save: true,
    }));
    answered(api.dispatch(Request::ProjectOpen { path: path.clone() }));
    answered(api.dispatch(Request::ProjectClose {
        path,
        save: false,
    }));
}

#[cfg(unix)]
#[test]
fn an_in_root_symlink_to_an_outside_project_is_refused() {
    use std::os::unix::fs::symlink;

    let (mut creator, scratch) = scratch_api();
    let outside = new_project(&mut creator, &scratch, "SymlinkTarget");
    answered(creator.dispatch(Request::ProjectClose {
        path: outside.clone(),
        save: true,
    }));

    let allowed = scratch.path().join("allowed");
    std::fs::create_dir(&allowed).expect("allowed root");
    let alias = allowed.join("alias");
    symlink(&outside, &alias).expect("symlink to outside project");

    let (mut restricted, _restricted_scratch) = scratch_api();
    restricted.restrict_writes_to(vec![allowed]);
    assert!(refused(restricted.dispatch(Request::ProjectOpen {
        path: alias.to_string_lossy().into_owned(),
    })));
    assert!(
        !Path::new(&outside).join(lock::FILE).exists(),
        "the symlink must not create a lock in the outside target"
    );
}

