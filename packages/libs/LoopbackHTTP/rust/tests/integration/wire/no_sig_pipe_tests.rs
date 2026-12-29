use super::socket_pair::apple::{assert_eof, fcntl, owned, pipe, protected, write, ConnectedListener};
use loopback_http::{POSIXSocket, SSEStream};
use std::io::Read;
use std::os::fd::{AsRawFd, IntoRawFd};
use std::os::unix::net::UnixStream;

#[test]
fn accepted_send_all_fails_without_sigpipe() {
    let conn = ConnectedListener::new();
    let _first = conn.accept();
    let client = ConnectedListener::connect(&conn.path);
    let accepted = conn.accept();
    assert!(protected(accepted.as_raw_fd()));
    drop(client);
    assert_eq!(POSIXSocket::recv(accepted.as_raw_fd(), 1), Some(vec![]));
    assert!(!POSIXSocket::send_all(accepted.as_raw_fd(), b"x"));
}

#[test]
fn accepted_sse_writes_fail_without_sigpipe() {
    let conn = ConnectedListener::new();
    let _first = conn.accept();
    let client = ConnectedListener::connect(&conn.path);
    let accepted = conn.accept();
    assert!(protected(accepted.as_raw_fd()));
    drop(client);
    assert_eq!(POSIXSocket::recv(accepted.as_raw_fd(), 1), Some(vec![]));
    let stream = SSEStream::new(accepted.as_raw_fd());
    assert!(!stream.write_head());
    assert!(!stream.send("x"));
    assert!(!stream.send_comment("x"));
}

#[test]
fn failure_closes_fd() {
    let mut fds = [-1; 2];
    // SAFETY: fds has space for both pipe descriptors.
    let rc = unsafe { pipe(fds.as_mut_ptr()) };
    assert_eq!(rc, 0);
    let writer = owned(fds[1]);
    // SAFETY: the live pipe descriptor accepts the integer fcntl argument.
    let rc = unsafe { fcntl(writer.as_raw_fd(), 73, 1) };
    assert_eq!(rc, 0);
    assert!(!POSIXSocket::apply_no_sig_pipe(fds[0]));
    // SAFETY: the writer is live and the one-byte buffer is valid.
    let written = unsafe { write(writer.as_raw_fd(), b"*".as_ptr(), 1) };
    assert_eq!(written, -1);
    assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(32));
}

#[test]
fn success_sets_option_and_keeps_fd() {
    let (a, _b) = UnixStream::pair().unwrap();
    let fd = a.into_raw_fd();
    let kept = POSIXSocket::apply_no_sig_pipe(fd);
    assert!(kept);
    let a = owned(fd);
    assert!(protected(a.as_raw_fd()));
    // SAFETY: a owns a live descriptor and F_GETFD takes no additional argument.
    let rc = unsafe { fcntl(a.as_raw_fd(), 1) };
    assert_ne!(rc, -1);
}

#[test]
fn public_accept_one_sets_no_sigpipe() {
    let conn = ConnectedListener::new();
    let accepted = conn.accept();
    assert!(protected(accepted.as_raw_fd()));
}

#[test]
fn refused_accept_retries_until_accept_failure_and_closes_server_end() {
    let mut conn = ConnectedListener::new();
    let mut calls = 0;
    let result = POSIXSocket::accept_one_protected(conn.listener.as_raw_fd(), |fd| {
        calls += 1;
        drop(owned(fd));
        false
    });
    let error = std::io::Error::last_os_error().raw_os_error();
    assert!(result.is_none());
    assert_eq!(calls, 1);
    assert_eq!(error, Some(35));
    assert_eof(&mut conn.client);
}

#[test]
fn refused_accept_returns_next_protected_connection() {
    let mut conn = ConnectedListener::new();
    let mut next_client = ConnectedListener::connect(&conn.path);
    let mut calls = 0;
    let result = POSIXSocket::accept_one_protected(conn.listener.as_raw_fd(), |fd| {
        calls += 1;
        if calls == 1 {
            drop(owned(fd));
            false
        } else {
            POSIXSocket::apply_no_sig_pipe(fd)
        }
    });
    assert_eof(&mut conn.client);
    assert_eq!(calls, 2);
    let accepted = owned(result.unwrap());
    assert!(protected(accepted.as_raw_fd()));
    assert!(POSIXSocket::send_all(accepted.as_raw_fd(), b"*"));
    let mut byte = [0];
    next_client.read_exact(&mut byte).unwrap();
    assert_eq!(byte, [0x2a]);
}
