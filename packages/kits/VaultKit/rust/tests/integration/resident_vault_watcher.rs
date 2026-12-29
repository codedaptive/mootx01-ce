use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, UNIX_EPOCH};

use crate::common::TempPath;
use vault_kit::VaultWatcher;

type Delivery = (Vec<String>, Vec<String>);

fn write(root: &Path, relative: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "text").unwrap();
}

fn watch(root: &Path) -> (VaultWatcher, Receiver<Delivery>) {
    let watcher = VaultWatcher::new(root.to_path_buf(), 1);
    let (tx, rx) = mpsc::channel();
    watcher.start(move |changed, deleted| { tx.send((changed, deleted)).unwrap(); }).unwrap();
    (watcher, rx)
}

const DELIVERY_DEADLINE: Duration = Duration::from_secs(15);

fn receive(rx: &Receiver<Delivery>) -> Delivery {
    rx.recv_timeout(DELIVERY_DEADLINE).expect("watcher delivery")
}

/// A whole tree renamed into the watched root at once, so one poll sees all
/// of it: files written one by one into a watched root can straddle a poll.
#[test]
fn new_visible_markdown_is_delivered_with_slash_relative_paths() {
    let holder = TempPath::dir("resident-watcher");
    let root = holder.path().join("vault");
    let staging = holder.path().join("staging");
    let (watcher, rx) = watch(&root);
    write(&staging, "top.md");
    write(&staging, "A/B/deep.md");
    write(&staging, "A/index.md");
    write(&staging, "A/notes.txt");
    fs::rename(&staging, &root).unwrap();
    let first = receive(&rx);
    fs::remove_file(root.join("top.md")).unwrap();
    let second = receive(&rx);
    assert_eq!(vec![first, second], vec![
        (vec!["A/B/deep.md".to_owned(), "A/index.md".to_owned(), "top.md".to_owned()], vec![]),
        (vec![], vec!["top.md".to_owned()]),
    ]);
    watcher.stop();
}

#[test]
fn deletion_is_delivered_as_deleted() {
    let vault = TempPath::dir("resident-watcher");
    write(vault.path(), "Notes/a.md");
    let (watcher, rx) = watch(vault.path());
    fs::remove_file(vault.path().join("Notes/a.md")).unwrap();
    assert_eq!(receive(&rx), (vec![], vec!["Notes/a.md".into()]));
    watcher.stop();
}

#[test]
fn files_present_at_start_are_not_delivered() {
    let vault = TempPath::dir("resident-watcher");
    write(vault.path(), "existing.md");
    let (watcher, rx) = watch(vault.path());
    write(vault.path(), "new.md");
    assert_eq!(receive(&rx), (vec!["new.md".into()], vec![]));
    watcher.stop();
}

#[test]
fn hidden_files_and_folders_are_not_delivered() {
    let vault = TempPath::dir("resident-watcher");
    let (watcher, rx) = watch(vault.path());
    write(vault.path(), ".obsidian/workspace.md");
    write(vault.path(), "A/.draft.md");
    write(vault.path(), "A/kept.md");
    assert_eq!(receive(&rx), (vec!["A/kept.md".into()], vec![]));
    watcher.stop();
}

#[test]
fn hidden_and_non_markdown_paths_are_never_delivered() {
    let vault = TempPath::dir("resident-watcher");
    let (watcher, rx) = watch(vault.path());
    write(vault.path(), ".obsidian/x.md");
    write(vault.path(), "visible.txt");
    write(vault.path(), "visible.md");
    assert_eq!(receive(&rx), (vec!["visible.md".into()], vec![]));
    watcher.stop();
}

#[test]
fn modified_time_change_delivers_the_file() {
    let vault = TempPath::dir("resident-watcher");
    write(vault.path(), "note.md");
    let (watcher, rx) = watch(vault.path());
    fs::File::options().write(true).open(vault.path().join("note.md")).unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000)).unwrap();
    assert_eq!(receive(&rx), (vec!["note.md".into()], vec![]));
    watcher.stop();
}

#[test]
fn missing_root_starts_empty_and_detects_a_later_file() {
    let vault = TempPath::dir("resident-watcher");
    let root = vault.path().join("absent");
    let (watcher, rx) = watch(&root);
    write(&root, "note.md");
    assert_eq!(receive(&rx), (vec!["note.md".into()], vec![]));
    watcher.stop();
}

#[cfg(unix)]
#[test]
fn symlinked_files_and_folders_are_not_delivered() {
    let vault = TempPath::dir("resident-watcher");
    let outside = TempPath::dir("resident-watcher-outside");
    write(outside.path(), "secret.md");
    let (watcher, rx) = watch(vault.path());
    std::os::unix::fs::symlink(outside.path().join("secret.md"), vault.path().join("link.md")).unwrap();
    std::os::unix::fs::symlink(outside.path(), vault.path().join("linked")).unwrap();
    write(vault.path(), "real.md");
    assert_eq!(receive(&rx), (vec!["real.md".into()], vec![]));
    watcher.stop();
}

#[cfg(unix)]
#[test]
fn symlinked_root_delivers_paths_relative_to_target() {
    let holder = TempPath::dir("resident-watcher");
    let target = holder.path().join("target");
    fs::create_dir(&target).unwrap();
    let link = holder.path().join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let (watcher, rx) = watch(&link);
    write(&target, "Wing/note.md");
    assert_eq!(receive(&rx), (vec!["Wing/note.md".into()], vec![]));
    watcher.stop();
}
