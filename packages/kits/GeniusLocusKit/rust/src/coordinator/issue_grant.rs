//! `EstateCoordinator::GRANT_ACTIVE_BIT`: Bit 0 of a grant audit entry's bitmap value marks the
//! grant as in force.
//! `EstateCoordinator::UNREADABLE_GRANT_CUSTODY_TOKEN`: The custody token a `GrantRevoked` audit
//! entry carries in `field_path` when the revoked grant's row could not be read after the
//! revocation was written (GENIUSLOCUSKIT_SPEC § grant revocation order).
//! `EstateCoordinator::issue_grant`: Issue a grant for the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - Grant dispatch
    //
    // Signing and scope-key derivation use the estate's custodied identity.

    /// Bit 0 of a grant audit entry's bitmap value marks the grant as in
    /// force. A `GrantIssued` entry transitions the value from `.Null` (the
    /// grant did not exist) to this bit set; a `GrantRevoked` entry
    /// transitions it from this bit set to `.Bitmap(0)` (cleared).
    pub(super) const GRANT_ACTIVE_BIT: u64 = 1;

    /// The custody token a `GrantRevoked` audit entry carries in `field_path`
    /// when the revoked grant's row could not be read after the revocation
    /// was written (GENIUSLOCUSKIT_SPEC § grant revocation order). It is not
    /// a custody-mode column token, so a reader can tell the audit entry's
    /// custody detail is missing rather than mistake it for a mode.
    pub const UNREADABLE_GRANT_CUSTODY_TOKEN: &'static str = "unreadable";

    /// Issue a grant for the estate addressed by `handle`.
    ///
    /// Constructs a `Grant` from `options`, inserts it into the estate's
    /// `GrantStore`, and delegates to `ScopeKeyVault::issue` for key
    /// material. Returns an `IssueGrantResult` containing the grant and
    /// (for modes 2, 3, and 4) the scope key to hand to the grantee; mode 1
    /// keeps its key inside the vault and returns none.
    ///
    /// Loads the estate's Ed25519 signing identity, signs the canonical payload,
    /// and uses the same seed for HKDF scope-key derivation. An unavailable
    /// identity returns `SigningKeyUnavailable` with LocusKit's description.
    ///
    /// `now` is Unix epoch seconds (1970-01-01 UTC), as the substrate uses throughout.
    pub fn issue_grant(
        &mut self,
        handle: &EstateHandle,
        options: GrantOptions,
        now: f64,
    ) -> Result<IssueGrantResult, GrantError> {
        // Validate the custody mode before touching storage.
        // Mode-3 requires both IP clearance and valid Lagrange parameters.
        // `threshold=0` or `total_shares < threshold` causes reconstruct()
        // to interpolate an empty point set, producing the zero field element
        // — a constant anyone can precompute, breaking the custody model.
        const MAX_DECAY_SHARES: usize = 255;
        if let CustodyMode::DecayDerived {
            experimental_ip_clearance_confirmed,
            threshold,
            total_shares,
            ..
        } = &options.custody_mode
        {
            if !experimental_ip_clearance_confirmed {
                return Err(GrantError::ExperimentalModeNotActivated);
            }
            if *threshold == 0 || *total_shares < *threshold || *total_shares > MAX_DECAY_SHARES {
                return Err(GrantError::InvalidCustodyParameters);
            }
        }

        let grant_id = Uuid::new_v4();
        let estate = self.registry.get(handle).ok_or(GrantError::GrantNotFound(grant_id))?;
        let signing_key = estate.signing_key()
            .map_err(|error| GrantError::SigningKeyUnavailable(error.to_string()))?;
        let seed = Zeroizing::new(signing_key.to_bytes());
        drop(signing_key);

        // The grant is issued at the instants a store round trip returns, so a
        // signature over it verifies after it is read back (R-22). `issued_at`
        // (`now`) and the time-aging start are stored as whole milliseconds,
        // and `Until` is stored in `lifetime_json` as millisecond ISO-8601
        // text, so every signed instant is taken to the millisecond.
        let lifetime = match options.lifetime {
            GrantLifetime::Until(t) => GrantLifetime::Until(Grant::stored_instant(t)),
            other => other,
        };
        let custody_mode = match options.custody_mode {
            CustodyMode::TimeAging(policy) => CustodyMode::TimeAging(DecayPolicy {
                started_at: Grant::stored_instant(policy.started_at),
                ..policy
            }),
            other => other,
        };
        let mut grant = Grant {
            id: grant_id,
            grantee_estate_id: options.grantee_estate_id,
            scope: options.scope,
            content_level: options.content_level,
            lifetime,
            custody_mode,
            re_share_permission: options.re_share_permission,
            // Every grant is issued at the full initial budget. The federation
            // layer debits it per recall. The canonical signing payload always
            // encodes INITIAL_INFERENCE_BUDGET (not the current debited value)
            // so the signature is stable across the grant's lifetime.
            inference_remaining_budget: Self::INITIAL_INFERENCE_BUDGET,
            issued_at: Grant::stored_instant(now),
            signature: vec![],
        };
        let payload = Grant::canonical_payload(
            grant.id, grant.grantee_estate_id, &grant.scope, grant.content_level,
            &grant.lifetime, &grant.custody_mode, &grant.re_share_permission,
            Self::INITIAL_INFERENCE_BUDGET, grant.issued_at,
        );
        let identity = convergence_kit::LocalIdentity::from_secret(*seed);
        grant.signature = identity.sign(&payload).to_vec();
        drop(identity);

        // Resolve per-estate vault and store, returning GrantNotFound for a
        // stale/unknown handle (repurposed as "estate not open" in grant context).
        let store = self.grant_stores.get_mut(handle)
            .ok_or(GrantError::GrantNotFound(grant.id))?;
        let vault = self.scope_vaults.get_mut(handle)
            .ok_or(GrantError::GrantNotFound(grant.id))?;

        let scope_key = vault.issue(&grant, seed.as_ref())?;
        drop(seed);

        // Persist the grant. A storage failure is fatal to the issue and is
        // reported as itself (`StorageFailure`); the caller may retry.
        store.insert(&grant)
            .map_err(|e| GrantError::StorageFailure(e.to_string()))?;

        // Emit the grant-issued audit entry now that the grant is persisted
        // and the scope key is in custody, so the estate's unified chain
        // records the grant lifecycle.
        self.append_grant_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::GrantIssued,
            grant.id,
            grant.custody_mode.column_token(),
            crate::audit::UnifiedAuditValue::Null,
            crate::audit::UnifiedAuditValue::Bitmap(Self::GRANT_ACTIVE_BIT),
            substrate_types::epoch_millis::epoch_millis_from_secs(now),
        )?;

        Ok(IssueGrantResult { grant, scope_key })
    }
}
