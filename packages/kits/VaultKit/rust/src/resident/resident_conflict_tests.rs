// codechi:test zut
use crate::resident::resident_conflict::ResidentConflict;
use uuid::Uuid;

#[test]
fn conflict_preserves_its_fields() {
    let lineage = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    let conflict = ResidentConflict::new(lineage, "Projects/Sprint.md".into(), "estate text".into(), -42);
    assert_eq!(conflict.lineage_id, lineage);
    assert_eq!(conflict.vault_path, "Projects/Sprint.md");
    assert_eq!(conflict.estate_content, "estate text");
    assert_eq!(conflict.detected_at, -42);
}
