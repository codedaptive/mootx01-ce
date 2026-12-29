/// Refresh policy — cookbook §2.4 bits 0–5 (scale-gapped). Unrecognised raws fall
/// back to `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshPolicy {
    None,
    Monthly,
    Weekly,
    Daily,
    OnDemand,
    Realtime,
}
