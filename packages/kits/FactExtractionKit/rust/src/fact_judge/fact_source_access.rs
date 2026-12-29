/// The access posture of the source a candidate came from: what a judge needs
/// to decide whether the source's text may leave the device. Built by the host
/// from the source drawer's adjective bits (sensitivity at bits 6-11,
/// exportability at bits 12-17), its capture-time provenance sensitivity
/// (provenance bits 30-35) and whether it is vault-class (operational bit 30
/// or LocusKit's vault-import rule);
/// FactExtractionKit reads the values, never the bitmaps. Swift twin:
/// `FactSourceAccess`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FactSourceAccess {
    /// The adjective sensitivity raw value: 0 normal, 16 elevated, 32
    /// restricted (the private tier), 48 secret.
    pub sensitivity: i64,
    /// The adjective exportability raw value: 0 private (the default), 32 public.
    pub exportability: i64,
    /// The sensitivity recorded at capture (provenance bits 30-35), the same
    /// raw values as `sensitivity`. Independent of the adjective value, which
    /// can be changed after capture, so a source captured secret and later
    /// relabelled normal still stays on the device; every other
    /// gate that lets drawer text out reads it too.
    pub provenance_sensitivity: i64,
    /// Whether the source is vault-class: the host sets it when LocusKit's
    /// vault-class flag (operational bit 30, `Drawer::is_vault_class`), which
    /// vault import writes on every drawer it captures, is set or when the
    /// drawer matches LocusKit's vault-import rule
    /// (`Drawer::matches_vault_import_rule`), so an unmarked vault drawer counts
    /// too: vault text is never sent to Jev.
    pub vault_class: bool,
}

impl FactSourceAccess {
    /// The posture of a request built without a source: nothing may leave.
    pub const LOCAL_ONLY: Self = Self { sensitivity: 48, exportability: 0, provenance_sensitivity: 48, vault_class: true };

    /// Whether text from this source may be sent off the device: exportable
    /// (public), both the adjective and the capture-time sensitivity in the
    /// normal tier (normal or elevated; any other raw value, including one
    /// between the tiers, is not) and not vault-class.
    pub fn permits_leaving_device(&self) -> bool {
        let normal_tier = |raw: i64| raw == 0 || raw == 16;
        self.exportability == 32 && normal_tier(self.sensitivity) && normal_tier(self.provenance_sensitivity)
            && !self.vault_class
    }
}
