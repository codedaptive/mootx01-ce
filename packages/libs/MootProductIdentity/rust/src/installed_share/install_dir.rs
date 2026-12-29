// installed_share/install_dir.rs — the install directory of an executable.

use std::path::{Path, PathBuf};

/// The absolute install directory of the executable at `executable`.
/// A relative input is taken against the working directory read at the call.
/// A resolvable executable is canonicalized, preserving its canonical spelling.
/// A launcher such as `~/.local/bin/mootx01` answers the placed binary's
/// directory. If resolution fails, `.` and `..` are folded lexically over
/// the cwd-joined input, without resolving parent links. If the working
/// directory cannot be read, the answer is unspecified and does not panic.
/// `<X>.app/Contents/MacOS/<exe>` answers the directory holding `<X>.app`;
/// any other executable, its own directory.
pub fn install_dir(executable: &Path) -> PathBuf {
    let executable = if executable.is_absolute() {
        executable.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(executable))
            .unwrap_or_else(|_| executable.to_path_buf())
    };
    let executable = std::fs::canonicalize(&executable).unwrap_or_else(|_| lexical(&executable));
    let mac_os = executable.parent().unwrap_or(Path::new("/"));
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if let Some(contents) = mac_os.parent() {
        if let Some(bundle) = contents.parent() {
            let is_app = bundle.extension().map(|e| e == "app").unwrap_or(false);
            if name(mac_os) == "MacOS" && name(contents) == "Contents" && is_app {
                return bundle.parent().unwrap_or(Path::new("/")).to_path_buf();
            }
        }
    }
    mac_os.to_path_buf()
}

/// `path` with `.` dropped and each `..` removing the component before it.
fn lexical(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => { out.pop(); }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
