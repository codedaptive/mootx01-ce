//! `ModeDeclaration`'s fail-open parser, its recognized mode and variant, and the unknown-name hint.

use super::{ModeDeclaration, MootMode, RecallVariant};

impl ModeDeclaration {
    /// Parse a mode declaration string. Always succeeds (fail-open).
    pub fn parse(raw: &str) -> ModeDeclaration {
        if let Some(eq_pos) = raw.find('=') {
            let name = raw[..eq_pos].to_string();
            let variant = raw[eq_pos + 1..].to_string();
            ModeDeclaration {
                mode_name: name,
                variant: Some(variant),
            }
        } else {
            ModeDeclaration {
                mode_name: raw.to_string(),
                variant: None,
            }
        }
    }

    /// The recognized MootMode for this declaration's name, or None for unrecognized names.
    pub fn recognized_mode(&self) -> Option<MootMode> {
        MootMode::parse(&self.mode_name)
    }

    /// The recognized RecallVariant for this declaration, or None when:
    ///   - the mode is not Recall
    ///   - no variant was specified (bare mode name)
    ///   - the variant string is unrecognized
    pub fn recognized_recall_variant(&self) -> Option<RecallVariant> {
        if self.recognized_mode() != Some(MootMode::Recall) {
            return None;
        }
        self.variant.as_deref().and_then(RecallVariant::parse)
    }

    /// Advisory hint text to append when the declaration contains something
    /// unrecognized (unknown mode or unknown variant). None when fully recognized.
    pub fn unknown_hint(&self) -> Option<String> {
        // Returns bare message text. The caller adds the "hint: " prefix when it writes
        // the wire text, so returning without it here avoids a doubled "hint: hint: …".
        let known_names: &[&str] = &["Recall", "Filing", "Lenses", "Vault", "Curator"];
        if !known_names.contains(&self.mode_name.as_str()) {
            return Some(format!(
                "mode \"{}\" is not in the mode roster (Recall, Filing, Lenses, Vault, Curator). \
                 Mode was accepted but has no effect — try mode:\"Recall\" or mode:\"Recall=Auto\".",
                self.mode_name
            ));
        }
        // Known mode name — check variant if present.
        if let Some(variant_str) = &self.variant {
            if self.recognized_recall_variant().is_none() {
                if self.recognized_mode() == Some(MootMode::Recall) {
                    return Some(format!(
                        "Recall variant \"{}\" is not recognized (Auto, Rows, Answer). \
                         Variant was accepted but has no effect — try mode:\"Recall=Auto\".",
                        variant_str
                    ));
                }
                // Non-Recall mode with a variant — not an error; variants don't apply.
                return Some(format!(
                    "mode \"{}\" does not support variants. \
                     Variant was accepted but has no effect — omit the ={}.",
                    self.mode_name, variant_str
                ));
            }
        }
        None
    }
}
