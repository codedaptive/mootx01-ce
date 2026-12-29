/// Env var overriding the local IPC control-channel path (UDS socket on Unix,
/// named-pipe seed on Windows).
pub const CONTROL_SOCKET_ENV_KEY: &str = "MOOT_MGR_CONTROL_SOCKET";
