use super::{TunnelDirection, TunnelLifecycle, TunnelOriginClass, TunnelStrength};
use crate::tunnel::Tunnel;
use substrate_kernel::bit_field;

impl Tunnel {
    /// Decode bits 0–2 of `operational_bitmap` as a `TunnelDirection`.
    pub fn direction(&self) -> TunnelDirection {
        TunnelDirection::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 3))
    }

    /// Decode bits 3–5 of `operational_bitmap` as a `TunnelLifecycle`.
    /// Undeclared raws 4–7 read as `Withdrawn`, never `Active` (LOCUSKIT_SPEC § B-8c);
    /// the stored bitmap is not rewritten.
    pub fn lifecycle(&self) -> TunnelLifecycle {
        TunnelLifecycle::from_raw(bit_field::extract_field(self.operational_bitmap, 3, 3))
    }

    /// Decode bits 6–8 of `operational_bitmap` as a `TunnelOriginClass`.
    pub fn origin_class(&self) -> TunnelOriginClass {
        TunnelOriginClass::from_raw(bit_field::extract_field(self.operational_bitmap, 6, 3))
    }

    /// Decode bits 9–11 of `operational_bitmap` as a `TunnelStrength`.
    /// Returns `Weak` for the intentionally-gapped scale raws (1, 3,
    /// 5, 7) and any future-reserved values.
    pub fn strength(&self) -> TunnelStrength {
        TunnelStrength::from_raw(bit_field::extract_field(self.operational_bitmap, 9, 3))
    }

    /// Decode bit 12 of `operational_bitmap`. True when a paired
    /// inverse tunnel exists in the substrate.
    pub fn has_inverse(&self) -> bool {
        bit_field::extract_flag(self.operational_bitmap, 12)
    }

    // ─── Retirement accessors ───────────────

    /// Bit 13 of `operational_bitmap` — retirement flag.
    ///
    /// Set to 1 when OMEGA retires an unreinforced dreamed tunnel. Cleared
    /// to 0 by `unretire_tunnel` when a subsequent co-recall re-forms the
    /// tunnel. A retired tunnel is excluded from active reads (`all_active_tunnels`,
    /// the dreaming suppression set) but preserved in full audit history —
    /// no hard delete. Reversible by design (§ 12.8).
    pub const IS_RETIRED_BIT: i64 = 1 << 13;

    /// True when this tunnel is retired (bit 13 of `operational_bitmap` is set).
    ///
    /// Retired tunnels are excluded from active tunnel reads. They remain in
    /// the database for audit continuity and may be un-retired when subsequent
    /// co-recall reinforces their endpoints again.
    pub fn is_retired(&self) -> bool {
        self.operational_bitmap & Self::IS_RETIRED_BIT != 0
    }

    /// Return a copy of this tunnel with bit 13 set (retired state).
    ///
    /// Used by `DrawerStore::retire_tunnel`. The caller is responsible for
    /// persisting the updated bitmap to the database and recording an audit
    /// diary entry (B-1: NeuronKit reaches this via the GLK seam, never
    /// directly).
    pub fn with_retired(&self) -> Tunnel {
        let mut copy = self.clone();
        copy.operational_bitmap |= Self::IS_RETIRED_BIT;
        copy
    }

    /// Return a copy of this tunnel with bit 13 cleared (active state).
    ///
    /// Used by `DrawerStore::unretire_tunnel` when a later co-recall
    /// re-reinforces a previously-retired dreamed tunnel.
    pub fn with_unretired(&self) -> Tunnel {
        let mut copy = self.clone();
        copy.operational_bitmap &= !Self::IS_RETIRED_BIT;
        copy
    }

    // ─── Review-ladder accessors ──

    /// Bit 14 of `operational_bitmap` — endorsed flag (review ladder:
    /// Rejected / Proposed / Endorsed / Accepted).
    ///
    /// Set when a model reviewer endorses a `Proposed` tunnel via the GLK
    /// endorsement verb. Endorsed is deliberately NOT a `TunnelLifecycle`
    /// case: the tunnel stays `Proposed`, and edge activation is
    /// human-authoritative — only `respond_to_tunnel(accept: true)` (the
    /// user path) moves lifecycle to `Active`. The endorsement ledger
    /// lives in `ext`; this bit is the cheap bitmap-tier filter over it.
    pub const IS_ENDORSED_BIT: i64 = 1 << 14;

    /// Bit 15 of `operational_bitmap` — contested flag.
    ///
    /// Set when the `ext` ledger holds BOTH a model endorsement and a
    /// model objection: genuine model disagreement, the most user-worthy
    /// review-queue position.
    pub const IS_CONTESTED_BIT: i64 = 1 << 15;

    /// True when at least one model reviewer endorsed this proposed
    /// tunnel (bit 14).
    pub fn is_endorsed(&self) -> bool {
        self.operational_bitmap & Self::IS_ENDORSED_BIT != 0
    }

    /// True when the ledger holds both a model endorsement and a model
    /// objection (bit 15).
    pub fn is_contested(&self) -> bool {
        self.operational_bitmap & Self::IS_CONTESTED_BIT != 0
    }

    /// Return a copy with the endorsed bit (14) set. Lifecycle bits are
    /// NOT touched — an endorsed tunnel stays `Proposed`; acceptance is
    /// the user's alone.
    pub fn with_endorsed(&self) -> Tunnel {
        let mut copy = self.clone();
        copy.operational_bitmap |= Self::IS_ENDORSED_BIT;
        copy
    }

    /// Return a copy with the contested bit (15) set. The endorsed bit is
    /// left as-is — a contested tunnel IS endorsed by someone; contested
    /// marks the disagreement, it does not erase the endorsement.
    pub fn with_contested(&self) -> Tunnel {
        let mut copy = self.clone();
        copy.operational_bitmap |= Self::IS_CONTESTED_BIT;
        copy
    }

    /// Return a copy of this tunnel with lifecycle bits 3–5 rewritten to
    /// `lifecycle`. Used by `DrawerStore::respond_to_tunnel` to move a
    /// `Proposed` tunnel to `Active` (accepted) or `Withdrawn` (rejected).
    /// The caller is responsible for persisting the updated bitmap.
    pub fn with_lifecycle(&self, lifecycle: TunnelLifecycle) -> Tunnel {
        let mut copy = self.clone();
        copy.operational_bitmap = substrate_kernel::bit_field::write_field(
            lifecycle.raw_value(),
            copy.operational_bitmap,
            3,
            3,
        );
        copy
    }
}
