//! The pure required-switch rule, `required_switch_decision`; its result type `RequiredSwitchDecision` has the bare-name file `required_switch_decision.rs`.

use super::RequiredSwitchDecision;

/// The decision for a URL value and a required-flag value, as read from the
/// environment (`None` when unset). A non-empty URL runs whatever the flag
/// says; an empty URL counts as none; without a URL only the exact flag text
/// "1" fails. Pure, so the rule is testable without mutating process env.
pub fn required_switch_decision(url: Option<&str>, required: Option<&str>) -> RequiredSwitchDecision {
    match url {
        Some(url) if !url.is_empty() => RequiredSwitchDecision::Run(url.to_owned()),
        _ if required == Some("1") => RequiredSwitchDecision::Fail,
        _ => RequiredSwitchDecision::Skip,
    }
}
