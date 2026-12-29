// codechi:test zut
use super::capabilities::capabilities;

#[test]
fn capabilities_are_in_contract_order() {
    assert_eq!(capabilities(), &[
        "memory.capture", "memory.read", "memory.mutate", "memory.connect", "connection.read",
        "fact.capture", "fact.read", "fact.review", "fact.retire", "journal.read",
        "recall.precise", "cognition.review", "estate.inspect",
    ]);
}
