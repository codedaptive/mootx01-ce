use super::proxy_message::ProxyMessage;
use crate::core::daemon_client;

pub(super) fn daemon_port(daemon_url: Option<&str>, resolved: impl FnOnce() -> u16) -> Result<u16, ProxyMessage> {
    match daemon_url {
        Some(url) => daemon_client::port_from_url(url).ok_or_else(|| ProxyMessage::DaemonUrlRefused(url.to_string())),
        None => Ok(resolved()),
    }
}
