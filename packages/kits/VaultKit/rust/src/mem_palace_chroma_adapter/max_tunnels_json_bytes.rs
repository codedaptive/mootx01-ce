/// Maximum size of `tunnels.json`, checked BEFORE the file is read.
///
/// 64 MiB against a measured 3,149 bytes on the real palace — a 21,311x
/// factor that looks extreme only because MemPalace writes one record per
/// explicit cross-wing link, so the file is tiny in every real palace.
/// 64 MiB still admits roughly 130,000 tunnel records at ~500 bytes each.
/// The cap exists to reject a multi-gigabyte file before it is opened,
/// not to be tight.
pub const MAX_TUNNELS_JSON_BYTES: usize = 67_108_864;
