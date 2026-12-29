use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::EstateMountState;

use super::node_tree_support::open;

#[test]
fn topology_change_signature_refusal() {
    for state in [EstateMountState::Quiesced, EstateMountState::Draining, EstateMountState::Unmounted] {
        let (mut coordinator, handle) = open();
        match state {
            EstateMountState::Quiesced => coordinator.quiesce(&handle).unwrap(),
            EstateMountState::Draining => coordinator.force_mount_state(&handle, state),
            EstateMountState::Unmounted => coordinator.close(&handle).unwrap(),
            _ => unreachable!(),
        }
        let expected = match state {
            EstateMountState::Unmounted => Ok("0,0,0,0,0,0,0,0,0,0,0".to_string()),
            _ => Err(VerbDispatchError::EstateQuiesced { estate_uuid: handle.estate_uuid }),
        };
        assert_eq!(coordinator.topology_change_signature(&handle), expected, "{state:?}");
    }
}
