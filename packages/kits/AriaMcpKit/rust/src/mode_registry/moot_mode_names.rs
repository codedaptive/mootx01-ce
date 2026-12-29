//! `MootMode`'s roster order, raw names, name parser and one-line contracts.

use super::MootMode;

impl MootMode {
    /// All modes in canonical order (Recall first — the primary use-case mode).
    pub fn all_cases() -> &'static [MootMode] {
        use MootMode::*;
        &[Recall, Filing, Lenses, Vault, Curator]
    }

    /// The raw string value as it appears in the `mode` argument.
    pub fn raw_value(&self) -> &'static str {
        match self {
            MootMode::Recall  => "Recall",
            MootMode::Filing  => "Filing",
            MootMode::Lenses  => "Lenses",
            MootMode::Vault   => "Vault",
            MootMode::Curator => "Curator",
        }
    }

    /// Parse a mode name string → MootMode. Returns None for unrecognized names.
    pub fn parse(name: &str) -> Option<MootMode> {
        match name {
            "Recall"  => Some(MootMode::Recall),
            "Filing"  => Some(MootMode::Filing),
            "Lenses"  => Some(MootMode::Lenses),
            "Vault"   => Some(MootMode::Vault),
            "Curator" => Some(MootMode::Curator),
            _ => None,
        }
    }

    /// One-line contract for this mode, shown in `moot_estate_status` modes section.
    pub fn contract(&self) -> &'static str {
        match self {
            MootMode::Recall  => "Find and read memories; hydrate only winners.",
            MootMode::Filing  => "Capture and organize; one fact per drawer.",
            MootMode::Lenses  => "Analyze the estate's shape; read-only.",
            MootMode::Vault   => "Import/export/reconcile; verify counts.",
            MootMode::Curator => "Review, confirm, retire; supersede not delete.",
        }
    }
}
