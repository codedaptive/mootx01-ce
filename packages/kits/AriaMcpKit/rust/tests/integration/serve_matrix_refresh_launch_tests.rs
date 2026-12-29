use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::server::RuntimeEstate;

use crate::scratch::ScratchDir;

const CASE_KEY: &str = "ARIA_MATRIX_LAUNCH_CHILD";
const ROOT_KEY: &str = "ARIA_MATRIX_LAUNCH_ROOT";
const ENTERED: &str = "MATRIX-LAUNCH-CHILD-ENTERED";
const STEP_PREFIX: &str = "LAUNCH-STEP ";
const MATRIX_STEP: &str = "LAUNCH-STEP MatrixRefreshLaunched";
const SERVE_RETURNED: &str = "SERVE-RETURNED";

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

macro_rules! serve_cases {
    ($( $name:ident: $http:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_serve_launch($http);
            }
        )+
    };
}

serve_cases! {
    http_serve_reports_matrix_launch: true,
    stdio_serve_reports_no_launch: false,
}

fn assert_serve_launch(http: bool) {
    let home = ScratchDir::new("serve-matrix-launch");
    let mut command = Command::new(std::env::current_exe().expect("current test binary"));
    command
        .args(["--exact", "serve_matrix_refresh_launch_tests::serve_matrix_launch_child", "--nocapture", "--test-threads=1"])
        .env(CASE_KEY, if http { "http" } else { "stdio" })
        .env(ROOT_KEY, home.path())
        .env_remove(EstatePosture::ENVIRONMENT_KEY)
        .env("HOME", home.path())
        .env("TMPDIR", home.path())
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("USERPROFILE", home.path())
        .env("LOCALAPPDATA", home.join("AppData").join("Local"))
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if http {
        command.env("MOOTX01_HTTP_PORT", "0");
    } else {
        command.env_remove("MOOTX01_HTTP_PORT");
    }
    let mut child = ChildGuard(command.spawn().expect("spawn child test binary"));
    let stderr = child.0.stderr.take().expect("child stderr");
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut observed = Vec::new();
    loop {
        match lines.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                let matrix = line == MATRIX_STEP;
                observed.push(line);
                if http && matrix {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("child deadline elapsed: {observed:?}"),
        }
    }
    assert!(observed.iter().any(|line| line == ENTERED), "child did not enter: {observed:?}");
    if http {
        child.0.kill().expect("stop HTTP child");
        child.0.wait().expect("reap HTTP child");
        assert!(observed.iter().any(|line| line == MATRIX_STEP), "{observed:?}");
    } else {
        let status = child.0.wait().expect("reap stdio child");
        assert!(observed.iter().any(|line| line == SERVE_RETURNED), "{observed:?}");
        assert!(status.success(), "stdio child failed: {status}; {observed:?}");
        assert!(!observed.iter().any(|line| line.starts_with(STEP_PREFIX)), "{observed:?}");
    }
}

#[test]
fn serve_matrix_launch_child() {
    if std::env::var_os(CASE_KEY).is_none() {
        return;
    }
    let root = std::path::PathBuf::from(std::env::var_os(ROOT_KEY).expect("scratch root"));
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(root));
    eprintln!("{ENTERED}");
    aria_mcp::runtime::install_serve_launch_probe(Arc::new(|step| eprintln!("{STEP_PREFIX}{step:?}")));
    aria_mcp::runtime::run_mounted(
        "mootx01",
        "",
        None,
        RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT },
        false,
        Vec::new(),
        1_700_000_000_000,
    );
    eprintln!("{SERVE_RETURNED}");
}
