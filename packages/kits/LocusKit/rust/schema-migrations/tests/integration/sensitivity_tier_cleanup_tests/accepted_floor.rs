// codechi:test rit

use locus_kit_schema_migrations::repair_locus_kit_access_fields;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use locus_kit::tunnel::Tunnel;
use substrate_types::RowState;
use uuid::Uuid;
use super::support::{NOW_MS, adjective_at, repair_estate, file_drawer, file_fact, write_adjective, snapshot, adjective_of, assert_only_rewritten};

#[test]
fn only_trust_seven_accepted_drawers_and_facts_are_rewritten() {
    let f = repair_estate();
    let accepted = RowState::Accepted as i64;
    let source = file_drawer(&f, "Jacke works at Kohler.");
    let accepted_6 = file_drawer(&f, "Maya lives in Lyon, accepted at trust six.");
    let accepted_7 = file_drawer(&f, "Maya lives in Lyon, accepted at trust seven.");
    let accepted_1 = file_drawer(&f, "Maya lives in Lyon, accepted at trust one.");
    let accepted_4 = file_drawer(&f, "Maya lives in Lyon, accepted at trust four.");
    let active_6 = file_drawer(&f, "Maya lives in Lyon, active at trust six.");
    let accepted_3 = file_drawer(&f, "Maya lives in Lyon, accepted at trust three.");
    let accepted_5 = file_drawer(&f, "Maya lives in Lyon, accepted at trust five.");
    write_adjective(f.storage.as_ref(), "drawers", &accepted_3.id, adjective_at(accepted, 3));
    write_adjective(f.storage.as_ref(), "drawers", &accepted_5.id, adjective_at(accepted, 5));
    write_adjective(f.storage.as_ref(), "drawers", &accepted_6.id, adjective_at(accepted, 6));
    write_adjective(f.storage.as_ref(), "drawers", &accepted_7.id, adjective_at(accepted, 7));
    write_adjective(f.storage.as_ref(), "drawers", &accepted_1.id, adjective_at(accepted, 1));
    write_adjective(f.storage.as_ref(), "drawers", &accepted_4.id, adjective_at(accepted, 4));
    write_adjective(f.storage.as_ref(), "drawers", &active_6.id, adjective_at(0, 6));
    let fact_6 = Uuid::new_v4().to_string();
    let fact_7 = Uuid::new_v4().to_string();
    file_fact(&f, &fact_6, &source);
    file_fact(&f, &fact_7, &source);
    write_adjective(f.storage.as_ref(), "kg_facts", &fact_6, adjective_at(accepted, 6));
    write_adjective(f.storage.as_ref(), "kg_facts", &fact_7, adjective_at(accepted, 7));
    let tunnel_6 = Tunnel::new(Uuid::new_v4().to_string(), "w".into(), "r".into(), "w".into(), "r2".into(),
        "references".into(), "test-agent".into(), NOW_MS);
    f.estate.add_tunnel(&tunnel_6).expect("file tunnel");
    write_adjective(f.storage.as_ref(), "tunnels", &tunnel_6.id, adjective_at(accepted, 6));
    let drawers_before = snapshot(f.storage.as_ref(), "drawers");
    let facts_before = snapshot(f.storage.as_ref(), "kg_facts");
    let tunnels_before = snapshot(f.storage.as_ref(), "tunnels");

    let first = repair_locus_kit_access_fields(f.storage.as_ref(), Some(&mint_schema_upgrade_admission()), NOW_MS).expect("first run");
    assert_eq!((first.drawers, first.kg_facts, first.tunnels), (1, 1, 0), "only the trust-7 rows are written");
    assert_eq!(first.forbidden_combinations, 2, "each written row is accepted at trust 6, which S-1 refuses");
    assert_eq!(first.total(), 2);

    let drawers_after = snapshot(f.storage.as_ref(), "drawers");
    let facts_after = snapshot(f.storage.as_ref(), "kg_facts");
    assert_eq!(adjective_of(&drawers_after[&accepted_7.id]), adjective_at(accepted, 6), "trust 7 becomes ambient, the state kept");
    assert_eq!(adjective_of(&facts_after[&fact_7]), adjective_at(accepted, 6), "trust 7 becomes ambient, the state kept");
    assert_only_rewritten(&drawers_before, &drawers_after, &[accepted_7.id.as_str()]);
    assert_only_rewritten(&facts_before, &facts_after, &[fact_7.as_str()]);
    assert_eq!(snapshot(f.storage.as_ref(), "tunnels"), tunnels_before, "the accepted tunnel at trust 6 is not rewritten");

    let second = repair_locus_kit_access_fields(f.storage.as_ref(), Some(&mint_schema_upgrade_admission()), NOW_MS).expect("second run");
    assert_eq!((second.drawers, second.kg_facts, second.tunnels), (0, 0, 0), "the second run writes no row");
    assert_eq!(second.forbidden_combinations, 0);
    assert_eq!(second.total(), 0);
    assert_eq!(snapshot(f.storage.as_ref(), "drawers"), drawers_after, "the second run leaves every drawer as it was");
    assert_eq!(snapshot(f.storage.as_ref(), "kg_facts"), facts_after, "the second run leaves every fact as it was");
    assert_eq!(snapshot(f.storage.as_ref(), "tunnels"), tunnels_before, "the second run leaves the tunnel as it was");
}
