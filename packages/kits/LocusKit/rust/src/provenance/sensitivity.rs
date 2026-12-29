/// Sensitivity at capture — per-drawer access posture frozen at the
/// moment of capture. Lives in bits 30–35 of `provenance` (6 bits
/// scale-gapped per cookbook §2.5; the raws 0/16/32/48 mirror
/// `AdjectiveSensitivity`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Sensitivity {
    Normal = 0,
    Elevated = 16,
    Restricted = 32,
    Secret = 48,
}
