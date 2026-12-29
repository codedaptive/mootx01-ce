/// Exportability axis — whether a row may leave the local estate.
/// Lives in bits 12–17 of `Drawer.adjective_bitmap` (6 bits, 64 values;
/// 2 used at raw 0 and 32, 62 reserved). Per cookbook §2.3.
///
/// Two cases at scale-gapped raw values 0 and 32 leave generous room
/// for intermediate tiers (e.g., a future `RestrictedShare` between
/// private and public) to slot in without disturbing existing
/// equality masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum AdjectiveExportability {
    /// Raw value 0. Non-exportable; content stays within the local estate.
    Private = 0,
    /// Raw value 32. Scale-gap of 32 from `Private` (cookbook §2.3) leaves
    /// generous room for intermediate tiers (e.g., restricted share, redacted
    /// export) without changing existing wire values.
    Public = 32,
}
