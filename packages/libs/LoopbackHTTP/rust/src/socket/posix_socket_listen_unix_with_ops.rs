use super::sys::{self, SUN_PATH_LEN};
use super::{POSIXSocket, SocketError, UnixListenOps, UnixListenStep};
use std::os::unix::io::RawFd;

impl POSIXSocket {
    #[doc(hidden)]
    pub fn listen_unix_with_ops(
        path: &str,
        ops: &mut impl UnixListenOps,
        mut on_step: impl FnMut(UnixListenStep),
    ) -> Result<RawFd, SocketError> {
        ops.unlink(path);
        let (fd, socket_error) = ops.socket();
        if fd < 0 {
            return Err(SocketError::Syscall("socket".into(), socket_error));
        }
        if sys::c_prefix(path).len() >= SUN_PATH_LEN {
            ops.close(fd);
            return Err(SocketError::PathTooLong);
        }
        let bind_error = ops.bind(fd);
        if bind_error != 0 {
            ops.close(fd);
            return Err(SocketError::Syscall("bind".into(), bind_error));
        }
        on_step(UnixListenStep::Bound);
        let chmod_error = ops.chmod(path, 0o600);
        if chmod_error != 0 {
            ops.close(fd);
            ops.unlink(path);
            return Err(SocketError::Syscall("chmod".into(), chmod_error));
        }
        on_step(UnixListenStep::OwnerOnly);
        let listen_error = ops.listen(fd, 16);
        if listen_error != 0 {
            ops.close(fd);
            ops.unlink(path);
            return Err(SocketError::Syscall("listen".into(), listen_error));
        }
        on_step(UnixListenStep::Listening);
        Ok(fd)
    }
}
