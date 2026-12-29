mod posix_socket;
mod posix_socket_accept_one;
mod posix_socket_accept_one_protected;
mod posix_socket_apply_no_sig_pipe;
mod posix_socket_listen_any_tcp;
mod posix_socket_listen_loopback_tcp;
mod posix_socket_listen_unix;
mod posix_socket_listen_unix_on_step;
mod posix_socket_listen_unix_with_ops;
mod posix_socket_recv;
mod posix_socket_send_all;
mod socket_error;
mod sys;
#[cfg(target_vendor = "apple")]
mod sys_darwin;
#[cfg(target_os = "linux")]
mod sys_linux;
mod system_unix_listen_ops;
mod unix_listen_ops;
mod unix_listen_step;

pub use posix_socket::POSIXSocket;
pub use socket_error::SocketError;
#[doc(hidden)]
pub use system_unix_listen_ops::SystemUnixListenOps;
#[doc(hidden)]
pub use unix_listen_ops::UnixListenOps;
pub use unix_listen_step::UnixListenStep;
