/// Fixed filing instant for charter hint drawers: 2000-01-01T00:00:00Z in
/// Unix MILLISECONDS (substrate i64-ms convention). Charters are reference
/// documentation, not recent memories, so they carry a fixed instant. A
/// provision-time wall-clock stamp would make them the newest rows in every
/// fresh estate, winning recency contests against real memories, and would
/// vary between builds, which breaks benchmark replay.
/// Must stay identical to the other port's declaration.
pub const CHARTER_SEED_UNIX_MS: i64 = 946_684_800_000;
