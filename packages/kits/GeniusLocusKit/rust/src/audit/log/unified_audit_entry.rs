// audit/log/unified_audit_entry.rs — one content-addressed audit entry: its
// wire encoding, content id and ordering key.

use substrate_types::hlc::HLC;

use super::{sha256, AuditTier, EntryUUID, UnifiedAuditValue, UnifiedAuditVerb};

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct UnifiedAuditEntry {
    pub id: [u8; 32],
    pub tier: AuditTier,
    pub hlc: HLC,
    pub verb: UnifiedAuditVerb,
    pub row_id: EntryUUID,
    pub field_path: String,
    pub before_value: UnifiedAuditValue,
    pub after_value: UnifiedAuditValue,
    pub origin_row_id: Option<EntryUUID>,
}

#[allow(clippy::too_many_arguments)] // wire-encoding functions require all fields; grouping would obscure the byte-identical contract
impl UnifiedAuditEntry {
    pub fn new(
        tier: AuditTier,
        hlc: HLC,
        verb: UnifiedAuditVerb,
        row_id: EntryUUID,
        field_path: impl Into<String>,
        before_value: UnifiedAuditValue,
        after_value: UnifiedAuditValue,
        origin_row_id: Option<EntryUUID>,
    ) -> Self {
        let field_path = field_path.into();
        let bytes = Self::wire_bytes(
            tier,
            hlc,
            verb,
            row_id,
            &field_path,
            &before_value,
            &after_value,
            origin_row_id,
        );
        let id = sha256(&bytes);
        Self {
            id,
            tier,
            hlc,
            verb,
            row_id,
            field_path,
            before_value,
            after_value,
            origin_row_id,
        }
    }

    /// Canonical wire-encoding bytes for the content hash.
    fn wire_bytes(
        tier: AuditTier,
        hlc: HLC,
        verb: UnifiedAuditVerb,
        row_id: EntryUUID,
        field_path: &str,
        before_value: &UnifiedAuditValue,
        after_value: &UnifiedAuditValue,
        origin_row_id: Option<EntryUUID>,
    ) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(tier.raw_value().as_bytes());
        out.push(0x1F);
        out.extend_from_slice(&hlc.wire_bytes());
        out.extend_from_slice(verb.raw_value().as_bytes());
        out.push(0x1F);
        out.extend_from_slice(&row_id.0);
        let path_bytes = field_path.as_bytes();
        let path_len = path_bytes.len() as u32;
        out.extend_from_slice(&path_len.to_le_bytes());
        out.extend_from_slice(path_bytes);
        out.extend_from_slice(&before_value.wire_bytes());
        out.extend_from_slice(&after_value.wire_bytes());
        match origin_row_id {
            Some(origin) => {
                out.push(0x01);
                out.extend_from_slice(&origin.0);
            }
            None => {
                out.push(0x00);
            }
        }
        out
    }

    pub(super) fn ordering_key(&self) -> (HLC, &'static str, [u8; 32]) {
        (self.hlc, self.tier.raw_value(), self.id)
    }

    /// Returns `true` if this entry's `id` matches the SHA-256 of its
    /// canonical wire encoding — i.e., the entry is self-consistent.
    ///
    /// Reuses the existing `wire_bytes` + `sha256` path that
    /// `UnifiedAuditEntry::new` uses, so the verification is
    /// byte-identical to the construction. A legitimate locally-produced
    /// entry always passes; an externally-supplied entry whose `id` was
    /// crafted to collide with a different entry fails.
    ///
    /// Called on every ingress path in `UnifiedAuditLog` (add, merge)
    /// as the structural defence against same-id/different-content CRDT forgery.
    pub(super) fn content_id_matches(&self) -> bool {
        let bytes = Self::wire_bytes(
            self.tier,
            self.hlc,
            self.verb,
            self.row_id,
            &self.field_path,
            &self.before_value,
            &self.after_value,
            self.origin_row_id,
        );
        sha256(&bytes) == self.id
    }
}
