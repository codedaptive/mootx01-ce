use crate::drawer::Drawer;

/// Compute the two digests binding an unfiled ARIA candidate to fresh lower
/// rows. Length prefixes preserve every field boundary.
pub fn conflict_proposal_digests(
    source: &Drawer,
    target: &Drawer,
    tier: u8,
    renewal_identity: &str,
) -> (String, String) {
    fn append(out: &mut Vec<u8>, value: &str) {
        out.extend_from_slice(&(value.len() as u64).to_be_bytes());
        out.extend_from_slice(value.as_bytes());
    }
    fn hex(bytes: [u8; 32]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
    fn drawer_material(drawer: &Drawer) -> Vec<u8> {
        let mut out = Vec::new();
        for value in [drawer.id.as_str(), drawer.parent_node_id.as_str(), drawer.content.as_str(), drawer.subject.as_deref().unwrap_or(""), drawer.added_by.as_str()] {
            append(&mut out, value);
        }
        out.extend_from_slice(&drawer.event_time.to_be_bytes());
        out.extend_from_slice(&drawer.filed_at.to_be_bytes());
        out.extend_from_slice(&drawer.adjective_bitmap.to_be_bytes());
        out.extend_from_slice(&drawer.operational_bitmap.to_be_bytes());
        out.extend_from_slice(&drawer.tombstoned_at.unwrap_or(i64::MIN).to_be_bytes());
        out
    }
    let source_material = drawer_material(source);
    let target_material = drawer_material(target);
    let source_digest = hex(substrate_kernel::sha256::hash(&source_material));
    let mut evidence = Vec::new();
    append(&mut evidence, &source_digest);
    append(&mut evidence, &hex(substrate_kernel::sha256::hash(&target_material)));
    evidence.push(tier);
    append(&mut evidence, renewal_identity);
    (source_digest, hex(substrate_kernel::sha256::hash(&evidence)))
}
