pub(super) fn hash(bytes: &[u8]) -> String { substrate_kernel::sha256::hash(bytes).iter().map(|b|format!("{b:02x}")).collect() }
pub(super) fn recordsafe_digest(text: &str) -> String { hash(text.as_bytes()) }
