// codechi:test zut
// Registry link query status and value type decisions.
use super::registry_link_outcome::registry_link_outcome;

#[test]
fn successful_reg_link_is_a_link() {
    assert_eq!(registry_link_outcome(0, 6).unwrap(), true);
}

#[test]
fn successful_other_types_are_not_links() {
    for value_type in [1, 3] {
        assert_eq!(registry_link_outcome(0, value_type).unwrap(), false);
    }
}

#[test]
fn missing_value_is_not_a_link_regardless_of_type() {
    for value_type in [0, 1, 3, 6] {
        assert_eq!(registry_link_outcome(2, value_type).unwrap(), false);
    }
}

#[test]
fn other_statuses_are_returned_as_os_errors() {
    for status in [5, 234] {
        let error = registry_link_outcome(status, 6).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(status));
    }
}
