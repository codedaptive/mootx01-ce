// codechi:test zit
// topology_estates_payload_tests.rs — TopologyEstatesPayload::build and its wire bytes, from
// the contract: one row per hosted entry in order, id and label as listed, primary on the
// first row only, counts from the given counts, and a pending row (no counts) omitting
// drawerCount, wingCount, roomCount, communityCount, edgeCounts and generatedTs.

use moot_mgr::api_payloads::encode_sorted;
use moot_mgr::topology_estates_payload::TopologyEstatesPayload;
use moot_mgr::topology_snapshot_counts::TopologySnapshotCounts;
use moot_mgr::EstateAdminEntry;

fn entry(uuid: &str, name: &str) -> EstateAdminEntry {
    EstateAdminEntry {
        estate_uuid: uuid.to_string(),
        estate_name: name.to_string(),
        kind: "GLK".to_string(),
        backend: "SQLite".to_string(),
        mount_state: "mounted".to_string(),
        duty_state: None,
    }
}

const COUNTED: &str = r#"{"nodes":[{"nounType":0},{"nounType":1}],"wings":[{}],"rooms":[{},{}],"communities":[{}],"edges":[{"edgeType":"kgFact"}],"structurePending":false,"generatedTs":"2023-11-14T22:13:20.000Z"}"#;
const PENDING: &str = r#"{"nodes":[],"edges":[],"structurePending":true}"#;

#[test]
fn topology_estates_payload_build() {
    let hosted = [entry("abcdef01-aaaa", "First"), entry("ABCDEF02-BBBB", "Second"), entry("abcdef03-cccc", "Third"), entry("abcdef04-dddd", "Fourth")];
    let counts = [TopologySnapshotCounts::read(COUNTED.as_bytes()), None, TopologySnapshotCounts::read(PENDING.as_bytes()), None];
    let rows: [(&[EstateAdminEntry], &str); 2] = [
        (
            &hosted,
            concat!(
                r#"{"estates":["#,
                r#"{"communityCount":1,"drawerCount":1,"edgeCounts":{"kgFact":1,"lattice":0,"tunnel":0},"generatedTs":"2023-11-14T22:13:20.000Z","id":"abcdef01-aaaa","label":"First","primary":true,"roomCount":2,"structurePending":false,"wingCount":1},"#,
                r#"{"id":"ABCDEF02-BBBB","label":"Second","primary":false,"structurePending":true},"#,
                r#"{"id":"abcdef03-cccc","label":"Third","primary":false,"structurePending":true},"#,
                r#"{"id":"abcdef04-dddd","label":"Fourth","primary":false,"structurePending":true}"#,
                r#"],"wireShape":"topology-v4"}"#
            ),
        ),
        (&[], r#"{"estates":[],"wireShape":"topology-v4"}"#),
    ];
    for (entries, expected) in rows {
        let payload = TopologyEstatesPayload::build(entries.iter().zip(counts.iter().cloned()));
        assert_eq!(String::from_utf8(encode_sorted(&payload).unwrap()).unwrap(), expected);
    }
}
