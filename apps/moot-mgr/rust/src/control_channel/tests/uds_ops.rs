// codechi:test zit
//! `listen_unix` call order and failure cleanup, against a fake `UdsOps`.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::cell::RefCell;
use std::ffi::CStr;
use std::io::{self, ErrorKind};

use crate::control_channel::listen_unix::listen_unix;
use crate::control_channel::uds_ops::UdsOps;

const PATH: &str = "/tmp/control.sock";

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Unlink(String),
    Socket,
    Bind { family: libc::sa_family_t, path: Vec<u8> },
    Chmod(String, libc::mode_t),
    Listen(libc::c_int),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Failure {
    Socket,
    Bind,
    Chmod,
    Listen,
}

struct FakeOps {
    calls: RefCell<Vec<Call>>,
    failure: Option<Failure>,
}

impl FakeOps {
    fn new(failure: Option<Failure>) -> Self {
        Self { calls: RefCell::new(Vec::new()), failure }
    }

    fn result(&self, failure: Failure) -> io::Result<()> {
        if self.failure == Some(failure) {
            Err(io::Error::from_raw_os_error(libc::EACCES))
        } else {
            Ok(())
        }
    }
}

impl UdsOps for FakeOps {
    type Fd = u32;

    fn unlink(&self, path: &CStr) {
        self.calls.borrow_mut().push(Call::Unlink(path.to_string_lossy().into_owned()));
    }

    fn socket(&self) -> io::Result<Self::Fd> {
        self.calls.borrow_mut().push(Call::Socket);
        self.result(Failure::Socket)?;
        Ok(42)
    }

    fn bind(&self, _fd: &Self::Fd, addr: &libc::sockaddr_un, _len: libc::socklen_t) -> io::Result<()> {
        let mut path = Vec::new();
        for byte in addr.sun_path.iter().map(|byte| byte.to_ne_bytes()[0]) {
            path.push(byte);
            if byte == 0 {
                break;
            }
        }
        self.calls.borrow_mut().push(Call::Bind { family: addr.sun_family, path });
        self.result(Failure::Bind)
    }

    fn chmod(&self, path: &CStr, mode: libc::mode_t) -> io::Result<()> {
        self.calls.borrow_mut().push(Call::Chmod(path.to_string_lossy().into_owned(), mode));
        self.result(Failure::Chmod)
    }

    fn listen(&self, _fd: &Self::Fd, backlog: libc::c_int) -> io::Result<()> {
        self.calls.borrow_mut().push(Call::Listen(backlog));
        self.result(Failure::Listen)
    }
}

fn bound_path() -> Call {
    Call::Bind {
        family: libc::AF_UNIX.try_into().unwrap(),
        path: b"/tmp/control.sock\0".to_vec(),
    }
}

#[test]
fn listen_unix_binds_then_chmods_then_listens() {
    let ops = FakeOps::new(None);
    let result = listen_unix(&ops, PATH);
    assert!(result.is_ok(), "listen must succeed; calls: {:?}", ops.calls.borrow());
    assert_eq!(
        *ops.calls.borrow(),
        vec![Call::Unlink(PATH.into()), Call::Socket, bound_path(),
             Call::Chmod(PATH.into(), 0o600), Call::Listen(libc::SOMAXCONN)],
        "bind must precede chmod 0600 and listen; full call log"
    );
}

#[test]
fn listen_unix_chmod_failure_unlinks_and_never_listens() {
    let ops = FakeOps::new(Some(Failure::Chmod));
    let result = listen_unix(&ops, PATH);
    assert!(result.is_err(), "chmod failure must return Err; calls: {:?}", ops.calls.borrow());
    assert_eq!(
        *ops.calls.borrow(),
        vec![Call::Unlink(PATH.into()), Call::Socket, bound_path(),
             Call::Chmod(PATH.into(), 0o600), Call::Unlink(PATH.into())],
        "chmod failure must unlink without listening; full call log"
    );
}

#[test]
fn listen_unix_listen_failure_unlinks() {
    let ops = FakeOps::new(Some(Failure::Listen));
    let result = listen_unix(&ops, PATH);
    assert!(result.is_err(), "listen failure must return Err; calls: {:?}", ops.calls.borrow());
    assert_eq!(
        *ops.calls.borrow(),
        vec![Call::Unlink(PATH.into()), Call::Socket, bound_path(),
             Call::Chmod(PATH.into(), 0o600), Call::Listen(libc::SOMAXCONN),
             Call::Unlink(PATH.into())],
        "listen failure must unlink after one attempt; full call log"
    );
}

#[test]
fn listen_unix_bind_failure_leaves_path() {
    let ops = FakeOps::new(Some(Failure::Bind));
    let result = listen_unix(&ops, PATH);
    assert!(result.is_err(), "bind failure must return Err; calls: {:?}", ops.calls.borrow());
    assert_eq!(
        *ops.calls.borrow(),
        vec![Call::Unlink(PATH.into()), Call::Socket, bound_path()],
        "bind failure must not unlink again, chmod, or listen; full call log"
    );
}

#[test]
fn listen_unix_rejects_overlong_path() {
    let ops = FakeOps::new(None);
    let result = listen_unix(&ops, &format!("/tmp/{}", "a".repeat(200)));
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidInput, "overlong path must be invalid; calls: {:?}", ops.calls.borrow());
    assert!(
        ops.calls.borrow().iter().all(|call| matches!(call, Call::Unlink(_))),
        "overlong path must not call socket, bind, chmod, or listen; full call log: {:?}", ops.calls.borrow()
    );
}

#[test]
fn listen_unix_rejects_nul_in_path() {
    let ops = FakeOps::new(None);
    let result = listen_unix(&ops, "/tmp/control\0.sock");
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidInput, "embedded NUL must be invalid; calls: {:?}", ops.calls.borrow());
    assert_eq!(*ops.calls.borrow(), vec![], "embedded NUL must call no ops; full call log");
}
