use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::EstateCatalog;
use persistence_kit::EstateEncryptionConfig;
use mootx01_cli::core::estate_open::catalog;
use mootx01_cli::exit;
use mootx01_cli::test_support::ConfigurationOverrideReset;

static SERIAL: Mutex<()> = Mutex::new(());
const CHILD: &str = "MOOTX01_DRAIN_ROOT_REBUILD_CHILD";

pub(super) fn selector(root: &Path) -> String {
    root.join("estates/drain-roots").to_string_lossy().into_owned()
}

fn provision(root: &Path) -> String {
    let record = catalog(Some(&selector(root))).unwrap().active().clone();
    fs::create_dir_all(&record.directory).unwrap();
    let path = record.database_path().to_string_lossy().into_owned();
    let reg = EstateRegistry::new_sqlite_with(
        &path, "aria-mcp-default", EstateOpening::for_record(&record), EstateEncryptionConfig::plaintext())
        .expect("provision the fixture estate");
    let mut coord = reg.coord.lock().unwrap();
    coord.set_meta(&reg.default.handle, "merkle_rollup_pending", "1").unwrap();
    for handle in coord.handles() {
        coord.close(&handle).expect("close the fixture estate");
    }
    record.name
}

pub(super) fn child_root() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os(CHILD)?);
    EstateCatalog::set_configuration_directory_override(Some(root.join("config")));
    Some(root)
}

pub(super) fn exit_with(code: ExitCode) -> ! {
    let number = if code == ExitCode::from(exit::OK) { exit::OK } else { exit::FAILURE };
    std::process::exit(i32::from(number))
}

pub(super) fn drain_in_child(test: &str) -> (Option<i32>, String, String) {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;
    let name = provision(root.path());
    let stdout = root.path().join("stdout");
    let stderr = root.path().join("stderr");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, root.path())
        .stdin(Stdio::null())
        .stdout(Stdio::from(File::create(&stdout).unwrap()))
        .stderr(Stdio::from(File::create(&stderr).unwrap()))
        .spawn()
        .expect("spawn the drain child");
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll the drain child") {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().expect("kill the timed-out drain child");
            child.wait().expect("reap the timed-out drain child");
            panic!("{test} child did not exit within 60 seconds");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    (status.code(), fs::read_to_string(stderr).unwrap(), name)
}
