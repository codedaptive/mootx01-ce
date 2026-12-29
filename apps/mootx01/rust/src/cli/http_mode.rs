//! `HttpMode`: the `--http` transport request (auto or an exact port).

/// §3/§4.1 HTTP transport request. `Auto` hunts upward from 4242 to the
/// first free port (service units use this); an explicit port is exact —
/// busy means fail, never hunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMode {
    Auto,
    Port(u16),
}
