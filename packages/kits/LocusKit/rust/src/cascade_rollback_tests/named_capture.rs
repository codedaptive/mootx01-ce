// codechi:test zit
use super::*;
use super::test_support::*;

#[test]
fn capture_named_active_supersedes(){run_backends(|s|named_success(s,State::Active,false,false));}
#[test]
fn capture_named_contested_supersedes(){run_backends(|s|named_success(s,State::Contested,false,false));}
#[test]
fn capture_named_accepted_supersedes(){run_backends(|s|named_success(s,State::Accepted,false,false));}
#[test]
fn capture_named_pending_refuses(){run_backends(|s|named_refusal(s,State::Pending,false,false,false));}
#[test]
fn capture_named_absent_refuses(){run_backends(|s|named_refusal(s,State::Active,true,false,false));}
#[test]
fn capture_named_lineage_mismatch_refuses(){run_backends(|s|named_refusal(s,State::Active,false,true,false));}
#[test]
fn capture_named_matching_lineage_supersedes(){run_backends(|s|named_success(s,State::Active,true,false));}
#[test]
fn capture_named_other_states_refuse(){run_backends(|s|{
 for state in [State::Superseded,State::Decayed,State::Withdrawn,State::Expired,State::Rejected,State::Tombstoned] {named_refusal(s,state,false,false,false);}
});}
#[test]
fn capture_batch_named_predecessor_supersedes(){run_backends(|s|named_success(s,State::Accepted,false,true));}
#[test]
fn capture_batch_named_refusal_rolls_back(){run_backends(|s|named_refusal(s,State::Pending,false,false,true));}
