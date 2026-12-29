use super::{TunnelReviewEntry, TunnelReviewLedger};

impl TunnelReviewLedger {
    // ─── Mutation (idempotent per reviewer) ─

    /// Record the lifecycle reviewer's identity.
    pub fn record_review(&mut self, reviewer: &str) {
        self.reviewed_by = Some(reviewer.to_string());
    }

    /// Record an endorsement. One vote per distinct endorser: a repeat by
    /// the same id updates at/tier only and returns false; a new endorser
    /// inserts sorted and returns true.
    pub fn record_endorsement(&mut self, by: &str, at_iso: &str, tier: i64) -> bool {
        Self::upsert(&mut self.endorsements, by, at_iso, tier)
    }

    /// Record a model objection. Same one-vote-per-reviewer rule.
    pub fn record_objection(&mut self, by: &str, at_iso: &str, tier: i64) -> bool {
        Self::upsert(&mut self.objections, by, at_iso, tier)
    }

    fn upsert(list: &mut Vec<TunnelReviewEntry>, by: &str, at_iso: &str, tier: i64) -> bool {
        if let Some(existing) = list.iter_mut().find(|e| e.by == by) {
            existing.at_iso = at_iso.to_string();
            existing.tier = tier;
            return false;
        }
        list.push(TunnelReviewEntry {
            by: by.to_string(),
            at_iso: at_iso.to_string(),
            tier,
        });
        list.sort_by(|a, b| a.by.cmp(&b.by));
        true
    }

    // ─── Derived facts ──────────────────────

    /// Distinct endorser count — the base of the review-queue weight.
    pub fn distinct_endorser_count(&self) -> usize {
        self.endorsements.len()
    }

    /// True when the ledger holds BOTH a model endorsement and a model
    /// objection — the contested condition (bit 15).
    pub fn is_contested_evidence(&self) -> bool {
        !self.endorsements.is_empty() && !self.objections.is_empty()
    }

    /// Latest review activity (endorsement or objection) as canonical
    /// ISO — lexicographic max IS chronological max for this format.
    pub fn latest_activity_iso(&self) -> Option<&str> {
        self.endorsements
            .iter()
            .chain(self.objections.iter())
            .map(|e| e.at_iso.as_str())
            .max()
    }
}
