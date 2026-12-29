use std::os::unix::io::RawFd;

#[doc(hidden)]
pub trait UnixListenOps {
    fn unlink(&mut self, path: &str);
    fn socket(&mut self) -> (RawFd, i32);
    fn bind(&mut self, fd: RawFd) -> i32;
    fn chmod(&mut self, path: &str, mode: u32) -> i32;
    fn listen(&mut self, fd: RawFd, backlog: i32) -> i32;
    fn close(&mut self, fd: RawFd);
}
