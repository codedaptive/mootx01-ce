#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaUpgradePath {
    Fresh,
    Upgrade { from: i32 },
    Current,
    Unsupported { found: i32 },
}
