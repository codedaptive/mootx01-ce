#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyDisposition {
    Silent,
    Relay,
    Error(String),
}
