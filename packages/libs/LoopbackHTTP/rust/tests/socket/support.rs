use loopback_http::{POSIXSocket, SocketError, UnixListenOps, UnixListenStep};
use std::cell::RefCell;
use std::os::unix::io::RawFd;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    Unlink(String),
    Socket,
    Bind(RawFd),
    Chmod(String, u32),
    Listen(RawFd, i32),
    Close(RawFd),
    Step(UnixListenStep),
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Errors {
    pub(crate) socket: i32,
    pub(crate) bind: i32,
    pub(crate) chmod: i32,
    pub(crate) listen: i32,
}

struct Recorder<'a> {
    log: &'a RefCell<Vec<Event>>,
    errors: Errors,
}

impl Recorder<'_> {
    fn push(&self, event: Event) {
        self.log.borrow_mut().push(event);
    }
}

impl UnixListenOps for Recorder<'_> {
    fn unlink(&mut self, path: &str) {
        self.push(Event::Unlink(path.to_owned()));
    }

    fn socket(&mut self) -> (RawFd, i32) {
        self.push(Event::Socket);
        if self.errors.socket == 0 {
            (7, 0)
        } else {
            (-1, self.errors.socket)
        }
    }

    fn bind(&mut self, fd: RawFd) -> i32 {
        self.push(Event::Bind(fd));
        self.errors.bind
    }

    fn chmod(&mut self, path: &str, mode: u32) -> i32 {
        self.push(Event::Chmod(path.to_owned(), mode));
        self.errors.chmod
    }

    fn listen(&mut self, fd: RawFd, backlog: i32) -> i32 {
        self.push(Event::Listen(fd, backlog));
        self.errors.listen
    }

    fn close(&mut self, fd: RawFd) {
        self.push(Event::Close(fd));
    }
}

pub(crate) fn run_recorded(path: &str, errors: Errors) -> (Result<RawFd, SocketError>, Vec<Event>) {
    let log = RefCell::new(Vec::new());
    let mut ops = Recorder { log: &log, errors };
    let result = POSIXSocket::listen_unix_with_ops(path, &mut ops, |step| log.borrow_mut().push(Event::Step(step)));
    (result, log.into_inner())
}
