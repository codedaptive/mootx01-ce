// codechi:test zut
#[test]
fn routing_predicate_sends_each_mode_to_the_matrix_step() {
    use super::super::super::upgrade::runs_install_routine;
    assert!(runs_install_routine(false, false));
    assert!(!runs_install_routine(false, true));
    assert!(!runs_install_routine(true, false));
    assert!(!runs_install_routine(true, true));
}
