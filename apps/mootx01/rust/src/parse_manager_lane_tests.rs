// codechi:test zit
use crate::cli::{parse, Command, ManagerLaneSub};

fn argv(parts: &[&str]) -> Vec<String> { parts.iter().map(|part| (*part).to_owned()).collect() }

#[test]
fn manager_lane_setup_parses() {
    assert_eq!(parse(&argv(&["manager-lane", "setup"])).unwrap(), Command::ManagerLane { sub: ManagerLaneSub::Setup });
}

#[test]
fn manager_lane_without_verb_is_usage_error() {
    assert!(parse(&argv(&["manager-lane"])).is_err());
}

#[test]
fn manager_lane_unknown_verb_is_usage_error() {
    assert!(parse(&argv(&["manager-lane", "reset"])).is_err());
}

#[test]
fn manager_lane_setup_extra_arguments_are_usage_errors() {
    for extra in ["extra", "--unknown"] {
        assert!(parse(&argv(&["manager-lane", "setup", extra])).is_err());
    }
}
