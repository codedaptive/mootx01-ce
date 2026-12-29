// MARK: - CaptureChannel

/// Capture channel — how the drawer's content entered the system.
/// Lives in bits 0–5 of `Drawer::operational_bitmap` (6 bits, 64 values;
/// 6 used, 58 reserved). Per cookbook §2.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum CaptureChannel {
    Typed = 0,
    Voiced = 1,
    Ocr = 2,
    /// Reserved for the three VaultKit importers (vault, JSON, palace). A new
    /// writer adds its fixed actor to `vault_import_rule::OTHER_IMPORTERS` in the
    /// same change or uses another channel; otherwise the vault-import rule
    /// makes its drawers vault-class for good.
    ImportedFile = 3,
    Sensor = 4,
    Actuator = 5,
    // Raw values 6–63 are reserved for future capture channels.
}
