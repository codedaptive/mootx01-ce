use substrate_types::hlc::HLC;
use uuid::Uuid;

// Raw first 16 bytes of SHA-256(UTF-8 "CorpusKit.erasureNamespace:"). These bytes
// are the UUIDv5 namespace, not a UUID with rewritten version or variant bits.
const NAMESPACE: Uuid = Uuid::from_bytes([
    0x92, 0xbe, 0xcb, 0x59, 0xe7, 0xeb, 0xa5, 0x55,
    0x9c, 0x7d, 0x75, 0x51, 0x18, 0x3c, 0xe0, 0xb8,
]);

/// Derive an immutable erasure fact's UUIDv5 from `source_id US physical US logical US node`.
/// The stamp fields use decimal ASCII and US is U+001F. The namespace is the raw bytes
/// `92becb59e7eba5559c7d7551183ce0b8`, identical in both ports.
pub fn erasure_uuid(source_id: &str, stamp: HLC) -> Uuid {
    Uuid::new_v5(&NAMESPACE, format!("{source_id}\u{1f}{}\u{1f}{}\u{1f}{}",
        stamp.physical_time, stamp.logical_count, stamp.node_id).as_bytes())
}
