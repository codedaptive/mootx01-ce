// codechi:test zit
use super::support::{run_recorded, Errors, Event};
use loopback_http::{SocketError, UnixListenStep};

const PATH: &str = "/tmp/lbh-order.sock";

fn unlink() -> Event {
    Event::Unlink(PATH.to_owned())
}

fn chmod() -> Event {
    Event::Chmod(PATH.to_owned(), 0o600)
}

#[test]
fn success_orders_operations_and_steps() {
    let (result, events) = run_recorded(PATH, Errors::default());
    assert_eq!(result, Ok(7));
    assert_eq!(
        events,
        vec![
            unlink(),
            Event::Socket,
            Event::Bind(7),
            Event::Step(UnixListenStep::Bound),
            chmod(),
            Event::Step(UnixListenStep::OwnerOnly),
            Event::Listen(7, 16),
            Event::Step(UnixListenStep::Listening),
        ]
    );
}

#[test]
fn chmod_failure_closes_and_unlinks() {
    let (result, events) = run_recorded(PATH, Errors { chmod: 1, ..Errors::default() });
    assert_eq!(result, Err(SocketError::Syscall("chmod".into(), 1)));
    assert_eq!(
        events,
        vec![unlink(), Event::Socket, Event::Bind(7), Event::Step(UnixListenStep::Bound), chmod(), Event::Close(7), unlink()]
    );
}

#[test]
fn listen_failure_closes_and_unlinks() {
    let (result, events) = run_recorded(PATH, Errors { listen: 48, ..Errors::default() });
    assert_eq!(result, Err(SocketError::Syscall("listen".into(), 48)));
    assert_eq!(
        events,
        vec![
            unlink(),
            Event::Socket,
            Event::Bind(7),
            Event::Step(UnixListenStep::Bound),
            chmod(),
            Event::Step(UnixListenStep::OwnerOnly),
            Event::Listen(7, 16),
            Event::Close(7),
            unlink(),
        ]
    );
}

#[test]
fn bind_failure_closes_without_unlinking_again() {
    let (result, events) = run_recorded(PATH, Errors { bind: 13, ..Errors::default() });
    assert_eq!(result, Err(SocketError::Syscall("bind".into(), 13)));
    assert_eq!(events, vec![unlink(), Event::Socket, Event::Bind(7), Event::Close(7)]);
}

#[test]
fn socket_failure_stops_after_unlink() {
    let (result, events) = run_recorded(PATH, Errors { socket: 24, ..Errors::default() });
    assert_eq!(result, Err(SocketError::Syscall("socket".into(), 24)));
    assert_eq!(events, vec![unlink(), Event::Socket]);
}

#[test]
fn oversized_path_closes_before_bind() {
    let path = format!("/tmp/{}", "x".repeat(200));
    let (result, events) = run_recorded(&path, Errors::default());
    assert_eq!(result, Err(SocketError::PathTooLong));
    assert_eq!(events, vec![Event::Unlink(path), Event::Socket, Event::Close(7)]);
}
