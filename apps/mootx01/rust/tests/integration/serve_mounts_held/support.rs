//! Shared fixtures: a scratch HOME and data directory, real estates made by the real binary, and a child `serve`.
//! This is the target's one setup file, so it runs past the 150-line small-files limit.
use std::fs::{self, File};
use std::net::TcpListener;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tempfile::TempDir;

// One serve at a time: the free port is probed, released and then bound by the child.
static SERVES: Mutex<()> = Mutex::new(());

/// How `dup` repeats the first mount's estate file.
#[derive(Clone, Copy)]
pub enum Repetition { FileSymlink, FileHardLink }

/// A temporary HOME and data directory; dropped with its estates.
pub struct Scratch {
    root: TempDir,
    home: PathBuf,
    data: PathBuf,
}

impl Scratch {
    pub fn new() -> Self {
        let root = TempDir::new().unwrap();
        let home = root.path().join("home");
        let data = root.path().join("data");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&data).unwrap();
        Self { root, home, data }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mootx01"));
        command.args(args).env("HOME", &self.home).env("XDG_DATA_HOME", &self.data).stdin(Stdio::null());
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("MOOTX01_") { command.env_remove(key); }
        }
        command
    }

    pub fn create(&self, name: &str) {
        let out = self.command(&["db", "create", name, "--no-encrypt", "--no-sensitive-tiers"]).output().unwrap();
        assert!(out.status.success(), "db create {name}: {}", String::from_utf8_lossy(&out.stderr));
    }

    pub fn estate(&self, name: &str) -> PathBuf { self.data.join("mootx01/databases").join(name) }

    pub fn duplicate(&self, target: &Path, repetition: Repetition) -> PathBuf {
        let duplicate = self.estate("dup");
        match repetition {
            Repetition::FileSymlink | Repetition::FileHardLink => {
                fs::create_dir_all(&duplicate).unwrap();
                let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(target.join("estate.json")).unwrap()).unwrap();
                manifest["name"] = "dup".into();
                fs::write(duplicate.join("estate.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
                let database = target.join("estate.sqlite");
                match repetition {
                    Repetition::FileSymlink => symlink(database, duplicate.join("estate.sqlite")).unwrap(),
                    Repetition::FileHardLink => fs::hard_link(database, duplicate.join("estate.sqlite")).unwrap(),
                }
            }
        }
        duplicate
    }

    pub fn failed_open_aliases(&self) -> (PathBuf, PathBuf, String) {
        let served = self.estate("served");
        let copy = self.estate("copy");
        let alias = self.estate("alias");
        fs::create_dir_all(&copy).unwrap();
        for entry in fs::read_dir(&served).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), copy.join(entry.file_name())).unwrap();
            }
        }
        let uuid: String = persistence_kit::sqlite_open_v2(
            copy.join("estate.sqlite"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ).unwrap().unwrap().query_row("SELECT value FROM manifest WHERE key = 'estate_uuid'", [], |row| row.get(0)).unwrap();
        fs::create_dir_all(&alias).unwrap();
        let manifest = fs::read(copy.join("estate.json")).unwrap();
        for (directory, name) in [(&copy, "copy"), (&alias, "alias")] {
            let mut json: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
            json["name"] = name.into();
            fs::write(directory.join("estate.json"), serde_json::to_vec(&json).unwrap()).unwrap();
        }
        fs::hard_link(copy.join("estate.sqlite"), alias.join("estate.sqlite")).unwrap();
        self.register("copy", &copy);
        self.register("alias", &alias);
        (copy, alias, uuid)
    }

    pub fn register(&self, name: &str, path: &Path) {
        let catalog = self.data.join("mootx01/estatecatalog.json");
        let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&catalog).unwrap()).unwrap();
        value["estates"].as_array_mut().unwrap().push(serde_json::json!({"name": name, "path": path}));
        fs::write(catalog, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    }

    pub fn serve(&self, mounts: &[&str]) -> Serve {
        let guard = SERVES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string();
        let mut args = vec!["serve", "--db", "served", "--http", &port];
        for name in mounts { args.extend(["--mount", *name]); }
        let stderr = self.root.path().join("stderr");
        let child = self.command(&args).stdout(Stdio::null()).stderr(File::create(&stderr).unwrap()).spawn().unwrap();
        Serve { child, stderr, port: port.parse().unwrap(), _guard: guard }
    }
}

pub struct Serve { child: Child, stderr: PathBuf, port: u16, _guard: MutexGuard<'static, ()> }

impl Serve {
    /// Waits for a skip line, the `marker` (when given) and the listener, which binds after every mount is decided.
    pub fn wait_for_skip(&mut self, marker: Option<&Path>) -> String {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let log = fs::read_to_string(&self.stderr).unwrap_or_default();
            if log.contains(" skipped: ") && marker.is_none_or(Path::exists)
                && std::net::TcpStream::connect(("127.0.0.1", self.port)).is_ok() { return log; }
            assert!(self.child.try_wait().unwrap().is_none(), "serve exited before the skip: {log}");
            assert!(Instant::now() < deadline, "serve did not reach the skip within 60s: {log}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Serve { fn drop(&mut self) { self.stop(); } }

pub fn filenames(directory: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    names
}

/// The stderr skip line for `dup`: the posture refusal for a symlink, the runtime's served-file text for a hard link.
pub fn skip_line(path: &Path, repetition: Repetition, position: usize) -> String {
    match repetition {
        Repetition::FileSymlink => format!("mootx01 serve: mount 'dup' skipped: estate encryption posture unavailable: estate manifest refused before the open posture could be decided: estate manifest at {} is unreadable: estate.sqlite is a symbolic link; estate files must be regular files in {}; remove `--mount dup` from the command.", path.join("estate.json").display(), path.display()),
        Repetition::FileHardLink => format!("mootx01 serve: mount '#{position} dup' skipped: the estate file {} is already served; an estate is served once; remove `--mount #{position} dup` from the command.", path.join("estate.sqlite").display()),
    }
}

/// The line `open_mount` prints (AriaMcpKit estate_registry.rs) before it opens a mount's database.
pub fn open_line(directory: &Path) -> String {
    format!("aria-mcp: opening mounted SQLite estate at {:?}", directory.join("estate.sqlite").to_string_lossy())
}

