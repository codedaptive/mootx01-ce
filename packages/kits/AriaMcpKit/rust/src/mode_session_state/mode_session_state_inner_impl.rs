//! `ModeSessionStateInner`'s defaults and its preference-bitmap accessors.

use std::collections::HashMap;

use super::ModeSessionStateInner;

impl ModeSessionStateInner {
    pub(super) fn new() -> Self {
        ModeSessionStateInner {
            // bit 0 = sticky_enabled = true; bit 1 = configured_from_estate = false
            session_preference_bitmap: 0b01,
            coaching_calls_x: 25,
            sticky_declaration: None,
            total_call_count: 0,
            tool_call_counts: HashMap::new(),
            last_tool_name: None,
            bigram_counts: HashMap::new(),
            mode_attribution_counts: HashMap::new(),
        }
    }

    pub(super) fn sticky_enabled(&self) -> bool {
        self.session_preference_bitmap & (1 << 0) != 0
    }

    pub(super) fn configured_from_estate(&self) -> bool {
        self.session_preference_bitmap & (1 << 1) != 0
    }

    pub(super) fn set_sticky_enabled(&mut self, value: bool) {
        if value {
            self.session_preference_bitmap |= 1 << 0;
        } else {
            self.session_preference_bitmap &= !(1 << 0);
        }
    }

    pub(super) fn set_configured_from_estate(&mut self, value: bool) {
        if value {
            self.session_preference_bitmap |= 1 << 1;
        } else {
            self.session_preference_bitmap &= !(1 << 1);
        }
    }
}
