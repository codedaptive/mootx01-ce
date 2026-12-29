// codechi:test zit
//! Tests of `EstatePosture` resolution and its pinned contract text.

use super::EstatePosture;

#[test]
fn absent_environment_is_live() {
    assert_eq!(EstatePosture::resolve(false, None), EstatePosture::Live);
}

#[test]
fn environment_one_freezes_and_other_values_stay_live() {
    assert_eq!(EstatePosture::resolve(false, Some("1")), EstatePosture::Frozen);
    for v in ["0", "true", "yes", ""] {
        assert_eq!(EstatePosture::resolve(false, Some(v)), EstatePosture::Live, "MOOTX01_FROZEN={v}");
    }
}

#[test]
fn flag_wins_over_environment() {
    assert_eq!(EstatePosture::resolve(true, Some("0")), EstatePosture::Frozen);
    assert_eq!(EstatePosture::resolve(true, None), EstatePosture::Frozen);
}

#[test]
fn contract_text_is_pinned() {
    assert_eq!(
        EstatePosture::FROZEN_LOG_LINE,
        "FROZEN: no background workers, no recall traces, mutating tools refused"
    );
    assert_eq!(
        EstatePosture::refusal_message("moot_file_memory"),
        "estate is frozen (serve --frozen): moot_file_memory is a mutating tool and was refused"
    );
    assert_eq!(
        EstatePosture::refusal_message_for_command("memory", Some("delete")),
        "estate is frozen (serve --frozen): memory command delete is not a read command and was refused"
    );
    assert_eq!(
        EstatePosture::refusal_message_for_command("memory", None),
        "estate is frozen (serve --frozen): memory command (missing) is not a read command and was refused"
    );
    assert_eq!(EstatePosture::Frozen.status_value(), "true");
    assert_eq!(EstatePosture::Live.status_value(), "false");
}
