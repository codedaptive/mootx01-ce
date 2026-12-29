use super::RefreshPolicy;

impl RefreshPolicy {
    pub fn from_raw(raw: i64) -> RefreshPolicy {
        match raw {
            0 => RefreshPolicy::None,
            16 => RefreshPolicy::Monthly,
            24 => RefreshPolicy::Weekly,
            32 => RefreshPolicy::Daily,
            48 => RefreshPolicy::OnDemand,
            56 => RefreshPolicy::Realtime,
            _ => RefreshPolicy::None,
        }
    }

    /// The scale-gapped raw value persisted in the operational bitmap
    /// (cookbook § 2.4 bits 0–5).
    pub fn raw_value(self) -> i64 {
        match self {
            RefreshPolicy::None => 0,
            RefreshPolicy::Monthly => 16,
            RefreshPolicy::Weekly => 24,
            RefreshPolicy::Daily => 32,
            RefreshPolicy::OnDemand => 48,
            RefreshPolicy::Realtime => 56,
        }
    }
}
