use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProxyMessage {
    DaemonUrlRefused(String),
    Bridging(u16),
    StdinReadError(String),
    StdinClosed,
}

impl fmt::Display for ProxyMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProxyMessage::DaemonUrlRefused(url) => write!(
                f,
                "mootx01 proxy: '--daemon-url' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got '{url}'."
            ),
            ProxyMessage::Bridging(port) => write!(f, "mootx01 proxy: bridging stdio ↔ http://127.0.0.1:{port}"),
            ProxyMessage::StdinReadError(text) => write!(f, "mootx01 proxy: stdin read error: {text}"),
            ProxyMessage::StdinClosed => f.write_str("mootx01 proxy: stdin closed, exiting"),
        }
    }
}
