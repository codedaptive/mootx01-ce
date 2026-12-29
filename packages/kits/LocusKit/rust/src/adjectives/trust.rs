/// Trust axis — how the substrate qualifies the row's reliability.
/// Lives in bits 18–23 of `Drawer.adjective_bitmap` (6 bits, 64 values;
/// 7 used at raw 0–6, 57 reserved). Per cookbook §2.3.
///
/// `Ord` is derived from the raw-value ordering, so comparisons such as
/// `drawer.trust >= Trust::Canonical` need no raw-value math. The raw order is
/// not a trust-strength order: that comparison also admits `Derived`,
/// `Proposed` and `Ambient`. The S-1 accept gate in `estate_verbs/mutate_at.rs` reads the
/// raw field and admits only the declared raws 3 to 5 (`Canonical`, `Derived`,
/// `Proposed`), so `Ambient` and every undeclared raw are refused (LOCUSKIT_SPEC § 9, `accept`).
/// `Ambient` (raw 6, cookbook §2.3) is the
/// trust tier for the ambient-sample noun type (cookbook §2.5); it orders
/// above `Proposed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i64)]
pub enum Trust {
    Verbatim = 0,
    Observed = 1,
    Imported = 2,
    Canonical = 3,
    Derived = 4,
    Proposed = 5,
    Ambient = 6, // Cookbook §2.3 trust tier.
                 // Raw values 7–63 are reserved for future trust tiers.
}
