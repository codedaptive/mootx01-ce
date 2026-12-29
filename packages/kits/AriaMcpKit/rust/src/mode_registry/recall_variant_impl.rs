//! `RecallVariant`'s parser and its `answer` arg value.

use super::RecallVariant;

impl RecallVariant {
    /// Parse from the variant string (the part after `=`). Case-sensitive.
    pub fn parse(variant: &str) -> Option<RecallVariant> {
        match variant {
            "Auto"   => Some(RecallVariant::Auto),
            "Rows"   => Some(RecallVariant::Rows),
            "Answer" => Some(RecallVariant::Answer),
            _ => None,
        }
    }

    /// The `answer` arg raw value this variant maps to.
    pub fn answer_mode_raw_value(&self) -> &'static str {
        match self {
            RecallVariant::Auto   => "auto",
            RecallVariant::Rows   => "never",
            RecallVariant::Answer => "always",
        }
    }
}
