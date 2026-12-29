use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;

use super::link_target_stays_in_lib;

fn unreadable(path: &Path, e: io::Error) -> String {
    format!("{} could not be read: {e}", path.display())
}

pub fn place_ort_lib(archive_lib: &Path, target_lib: &Path) -> Result<(), String> {
    if fs::symlink_metadata(archive_lib).map_err(|e| unreadable(archive_lib, e))?.is_symlink() {
        return Err(format!("{} is a link; nothing was placed", archive_lib.display()));
    }
    refuse_escaping_links(archive_lib, Path::new(""))?;
    copy_tree(archive_lib, target_lib)
}

fn refuse_escaping_links(dir: &Path, folder: &Path) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| unreadable(dir, e))? {
        let entry = entry.map_err(|e| unreadable(dir, e))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| unreadable(&path, e))?;
        if kind.is_dir() {
            refuse_escaping_links(&path, &folder.join(entry.file_name()))?;
        } else if kind.is_symlink() {
            let target = fs::read_link(&path).map_err(|e| unreadable(&path, e))?;
            if !link_target_stays_in_lib(folder, &target) {
                return Err(format!(
                    "{} links to {}, which is absolute or leaves lib/; nothing was placed",
                    path.display(),
                    target.display()
                ));
            }
            if fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
                return Err(format!(
                    "{} links to {}, a directory; nothing was placed",
                    path.display(),
                    target.display()
                ));
            }
        }
    }
    Ok(())
}

fn copy_tree(archive_lib: &Path, target_lib: &Path) -> Result<(), String> {
    fs::create_dir_all(target_lib).map_err(|e| format!("{} could not be created: {e}", target_lib.display()))?;
    for entry in fs::read_dir(archive_lib).map_err(|e| unreadable(archive_lib, e))? {
        let entry = entry.map_err(|e| unreadable(archive_lib, e))?;
        let (from, name) = (entry.path(), entry.file_name());
        let to = target_lib.join(&name);
        let kind = entry.file_type().map_err(|e| unreadable(&from, e))?;
        if kind.is_dir() {
            copy_tree(&from, &to)?;
            continue;
        }
        place_entry(&from, target_lib, &name, kind.is_symlink())
            .map_err(|e| format!("{} could not be placed at {}: {e}", from.display(), to.display()))?;
    }
    Ok(())
}

fn place_entry(from: &Path, target_lib: &Path, name: &OsStr, is_link: bool) -> io::Result<()> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let staging = target_lib.join(format!(".{}.staging-{}-{nanos}", name.to_string_lossy(), std::process::id()));
    let staged = if is_link { copy_link(from, &staging) } else { fs::copy(from, &staging).map(drop) };
    let placed = staged.and_then(|()| fs::rename(&staging, target_lib.join(name)));
    if placed.is_err() {
        let _ = fs::remove_file(&staging);
    }
    placed
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(from)?, to)
}

#[cfg(windows)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    let link = fs::read_link(from)?;
    if fs::metadata(from).is_ok_and(|m| m.is_dir()) {
        std::os::windows::fs::symlink_dir(link, to)
    } else {
        std::os::windows::fs::symlink_file(link, to)
    }
}
