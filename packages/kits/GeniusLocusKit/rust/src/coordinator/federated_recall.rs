//! `EstateCoordinator::federated_recall`: Grant-gated cross-estate federated read.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - federated_recall

    /// Grant-gated cross-estate federated read.
    ///
    /// Behavior, fail-closed:
    ///
    /// 1. Resolve both handles — a stale handle on either side returns
    ///    `EstateNotOpen`.
    /// 2. Read the **source** estate's grant store (mutable — needed for
    ///    budget debit in step 6).
    /// 3. Filter active (non-revoked) grants to those whose
    ///    `grantee_estate_id` equals the requester's UUID. None →
    ///    `CrossEstateReadRefused { NoActiveGrant }`.
    /// 4. Among matching grants, require at least one unexpired at `now`
    ///    (Unix epoch seconds, Rust port). Pick the one with highest
    ///    `content_level` to give the requester maximum entitled access.
    ///    All expired → `CrossEstateReadRefused { GrantExpired }`.
    /// 5. CustodyMode gate (per-mode semantics):
    ///    - `Mediated`: vault must hold the scope key for the grant. If the
    ///      vault has no key, refuse with `CustodyRefused`.
    ///      the vault's `holds_scope_key` check serves as the live presence
    ///      check (the Rust `ScopeKeyVault` does not serve session keys on
    ///      demand — that is a v1.0 access surface concern; this check is the
    ///      enforcement at the substrate coordinator layer).
    ///    - `HandedOver`: no vault check. Expiry in step 4 covers the window.
    ///    - `DecayDerived`: lifetime expiry in step 4 covers the decay window.
    ///      If we reach here the window has not elapsed; accept.
    ///    - `TimeAging` (mode 4): the grant's effective content level attenuates
    ///      by its decay policy (half-life of elapsed time since started_at,
    ///      floored at floor) against injected `now`. Decayed to 0 (floor 0) →
    ///      refuse `CustodyRefused`; otherwise step 8 gates with the attenuated
    ///      level.
    ///    - Any other mode: fail-closed, refuse `CustodyRefused`.
    /// 6. InferenceRemainingBudget gate: re-read the current budget from the
    ///    store. If budget <= 0.0, refuse `BudgetExhausted`. Otherwise debit
    ///    `BUDGET_DEBIT_PER_READ` (0.01) atomically before the read. Single-
    ///    threaded coordinator means no concurrent double-spend possible.
    /// 7. Recall from the source estate. `now_unix` drives the LocusKit bitmap
    ///    clock (Unix seconds).
    /// 8. Content-level sensitivity gate: exclude drawers whose
    ///    `adjective_sensitivity().raw_value()` > `grant.content_level`.
    /// 9. Scope subtree filter: exclude drawers outside the granted
    ///    wing/room/lattice subtree/single row.
    /// 10. Return `FederatedRecallResult` with the filtered drawers and grant.
    ///
    /// Both `now` (Unix epoch seconds, grant expiry) and `now_unix` (Unix
    /// epoch seconds, LocusKit bitmap evaluation) are explicit for determinism.
    /// `now` is `f64` for compatibility with grant lifetime arithmetic;
    /// `now_unix` is `i64` for LocusKit bitmap integer evaluation.
    /// `&mut self` is required by the budget debit in step 6.
    pub fn federated_recall(
        &mut self,
        frame: RecallFrame,
        source: &EstateHandle,
        requested_by: &EstateHandle,
        now: f64,
        now_unix: i64,
    ) -> Result<FederatedRecallResult, GeniusLocusKitError> {
        // 1. Resolve both handles fail-closed.
        let _ = self.estate_for(source)?;
        let _ = self.estate_for(requested_by)?;

        let requester_uuid = Uuid::from_bytes(requested_by.estate_uuid);
        let source_uuid = Uuid::from_bytes(source.estate_uuid);

        // 2. Source estate's grant store (immutable borrow for steps 3–5).
        let authorizing_grant = {
            let store = match self.grant_stores.get(source) {
                Some(s) => s,
                None => return Err(GeniusLocusKitError::EstateNotOpen {
                    estate_uuid: source.estate_uuid,
                }),
            };

            // 3. Grantee-scoped filter over active grants.
            // active() queries the storage and returns Result; a storage failure
            // here is surfaced as CrossEstateReadRefused / NoActiveGrant (fail-closed).
            let matching: Vec<_> = store.active(now)
                .unwrap_or_default()
                .into_iter()
                .filter(|sg| sg.grant.grantee_estate_id == requester_uuid)
                .collect();
            if matching.is_empty() {
                return Err(GeniusLocusKitError::CrossEstateReadRefused {
                    source: source_uuid,
                    requester: requester_uuid,
                    reason: FederatedReadRefusalReason::NoActiveGrant,
                });
            }

            // 4. Require at least one unexpired grant; pick highest content_level.
            // A permanent grant (None expiry) is always valid.
            let authorizing = matching
                .iter()
                .filter(|sg| {
                    match sg.grant.lifetime.expiry(sg.grant.issued_at) {
                        None => true,
                        Some(expiry) => expiry >= now,
                    }
                })
                .max_by_key(|sg| sg.grant.content_level);
            match authorizing {
                Some(sg) => sg.grant.clone(),
                None => return Err(GeniusLocusKitError::CrossEstateReadRefused {
                    source: source_uuid,
                    requester: requester_uuid,
                    reason: FederatedReadRefusalReason::GrantExpired,
                }),
            }
        };

        // The effective content level the grant exposes at `now`. For every
        // mode except time-aging this is the grant's persisted content_level;
        // mode 4 attenuates it by its decay policy in the custody gate below.
        let mut effective_content_level = authorizing_grant.content_level;

        // Verify the grant signature before any cross-estate recall.
        //
        // Verify the grant's Ed25519 signature against the GRANTER's registered
        // identity public key. Trust derives from the registry — the manifest-persisted
        // public key for the source estate — NOT from any field in the grant blob.
        // Same registered-key trust anchor as `pull()` in ConvergenceKit's
        // FederationSyncEngine.
        //
        // Migration posture (D9): this path is strictly local in-process (I-13
        // invariant — no network crossing, both estates open in the same coordinator).
        // An empty signature is allowed because local grants
        // that predate the signing scheme carry no cross-estate exposure. A non-empty
        // signature that fails verification against the granter's registered key is
        // always rejected.
        if !authorizing_grant.signature.is_empty() {
            use base64::Engine as _;
            let b64 = base64::engine::general_purpose::STANDARD;
            // Retrieve the source estate's registered public key from its manifest.
            // estate_for() is an immutable borrow on registry — safe here because
            // the mutable borrow on grant_stores (step 3 block) has been released.
            let source_estate = self.estate_for(source)
                .map_err(|_| GeniusLocusKitError::EstateNotOpen { estate_uuid: source.estate_uuid })?;
            let manifest = source_estate.manifest()
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("manifest read failed during grant signature check: {e}"),
                })?;
            let pub_key_b64 = manifest.ed25519_public_key.ok_or_else(|| {
                GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: "source estate has no Ed25519 public key in manifest \
                             — cannot verify grant signature"
                        .to_string(),
                }
            })?;
            let pub_key_bytes = b64.decode(&pub_key_b64)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("Ed25519 public key base64 decode failed: {e}"),
                })?;
            // Reconstruct the canonical verification payload with the initial
            // budget (1.0).
            //
            // The grant store's debit_budget mutates the persisted grant's
            // inference_remaining_budget in place (step 6 below). When
            // active() returns the grant on a second or later recall, the
            // stored value is the debited budget (e.g. 0.99 after one read).
            // Calling authorizing_grant.signing_payload() at that point
            // produces different bytes than were signed at issue time —
            // breaking signature verification for every recall after the first
            // even though the grant is valid and budget remains.
            //
            // The granter always signs with inferenceRemainingBudget: 1.0 (the
            // full initial allotment). Reconstructing with 1.0 here keeps the
            // signed bytes stable across all debits.
            let signing_payload = Grant::canonical_payload(
                authorizing_grant.id,
                authorizing_grant.grantee_estate_id,
                &authorizing_grant.scope,
                authorizing_grant.content_level,
                &authorizing_grant.lifetime,
                &authorizing_grant.custody_mode,
                &authorizing_grant.re_share_permission,
                Self::INITIAL_INFERENCE_BUDGET, // canonical initial budget — byte-identical to signing time
                authorizing_grant.issued_at,
            );
            if !convergence_kit::verify_signature(
                &authorizing_grant.signature,
                &signing_payload,
                &pub_key_bytes,
            ) {
                return Err(GeniusLocusKitError::CrossEstateReadRefused {
                    source: source_uuid,
                    requester: requester_uuid,
                    reason: FederatedReadRefusalReason::InvalidGrantSignature,
                });
            }
        }
        // Empty signature: legacy pre-signing grant. Allowed on this local
        // in-process path (I-13 invariant). No cross-estate exposure.

        // 5. CustodyMode gate. Each mode's recall-path semantics.
        {
            let vault = match self.scope_vaults.get(source) {
                Some(v) => v,
                None => return Err(GeniusLocusKitError::EstateNotOpen {
                    estate_uuid: source.estate_uuid,
                }),
            };
            match &authorizing_grant.custody_mode {
                CustodyMode::Mediated => {
                    // Mode 1: vault must hold the scope key. If the vault has
                    // no key for this grant (estate restarted, key never loaded),
                    // the source cannot serve a mediated live read.
                    if !vault.holds_scope_key(authorizing_grant.id) {
                        return Err(GeniusLocusKitError::CrossEstateReadRefused {
                            source: source_uuid,
                            requester: requester_uuid,
                            reason: FederatedReadRefusalReason::CustodyRefused,
                        });
                    }
                }
                CustodyMode::HandedOver => {
                    // Mode 2: key handed to recipient; offline reads within window.
                    // Expiry in step 4 already covers the grant window.
                }
                CustodyMode::DecayDerived { .. } => {
                    // Mode 3: lifetime expiry in step 4 covers the decay window.
                    // If we reach here the window has not elapsed; accept.
                }
                CustodyMode::TimeAging(policy) => {
                    // Mode 4: the grant's effective content level attenuates by
                    // its decay policy (half-life of elapsed time since
                    // started_at, floored at floor), computed against injected
                    // `now`. A grant decayed to an effective level of 0 (floor 0)
                    // has aged out of all access and is refused. The attenuated
                    // level narrows the content-level gate in step 8.
                    let eff = policy.effective_level(authorizing_grant.content_level, now);
                    if eff <= 0 {
                        return Err(GeniusLocusKitError::CrossEstateReadRefused {
                            source: source_uuid,
                            requester: requester_uuid,
                            reason: FederatedReadRefusalReason::CustodyRefused,
                        });
                    }
                    effective_content_level = eff;
                }
            }
        }

        // 6. InferenceRemainingBudget gate and debit.
        // Re-read the current budget from the store to capture any prior debits
        // (single-threaded coordinator, so no concurrent race, but re-read is
        // the correct read-then-write pattern for the debit).
        // Debit atomically before the read proceeds so no read succeeds without
        // consuming from the budget.
        {
            let store = match self.grant_stores.get_mut(source) {
                Some(s) => s,
                None => return Err(GeniusLocusKitError::EstateNotOpen {
                    estate_uuid: source.estate_uuid,
                }),
            };
            // Re-read the current budget from storage. A storage failure is
            // fail-closed: treat as exhausted (0.0) to refuse the read rather
            // than grant content on a degraded storage path.
            let current_budget = store.get(authorizing_grant.id)
                .ok()
                .flatten()
                .map(|sg| sg.grant.inference_remaining_budget)
                .unwrap_or(0.0);
            if current_budget <= 0.0 {
                return Err(GeniusLocusKitError::CrossEstateReadRefused {
                    source: source_uuid,
                    requester: requester_uuid,
                    reason: FederatedReadRefusalReason::BudgetExhausted,
                });
            }
            // Debit persisted before the read returns content. Atomic within
            // the per-storage write lock (InMemoryStorage: Mutex; SQLite: WAL
            // write serialisation).
            //
            // Fail-closed: if the debit write fails, refuse the read. A storage
            // error on debit means we cannot guarantee the budget decrement was
            // recorded — returning content on a failed debit would allow unbounded
            // reads against a grant whose budget can no longer be decremented.
            // A debit write failure propagates as a thrown error and the read
            // returns no content.
            store.debit_budget(authorizing_grant.id, Self::BUDGET_DEBIT_PER_READ)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("budget debit write failed — read refused (fail-closed): {e}"),
                })?;
        }

        // Evaluate only candidates this grant may disclose. This uses the
        // source estate and caller frame, never another estate or rows outside
        // the grant's content/scope boundary, before applying LocusKit's
        // default sensitivity ceiling for the observable count.
        let mut authorized_candidates = self
            .recall_stores
            .get(source)
            .and_then(|store| store.all_drawers_bounded(None).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|drawer| drawer.adjective_sensitivity().raw_value() <= effective_content_level)
            .collect::<Vec<_>>();
        let authorized_node_names = build_node_name_map(
            self.node_stores.get(source), &authorized_candidates);
        authorized_candidates = match &authorizing_grant.scope {
            crate::grants::GrantScope::WholeEstate => authorized_candidates,
            crate::grants::GrantScope::Wing(name) => authorized_candidates.into_iter().filter(|drawer| {
                authorized_node_names.get(&drawer.parent_node_id)
                    .map(|(wing, _)| wing == name)
                    .unwrap_or(false)
            }).collect(),
            crate::grants::GrantScope::Room(name) => authorized_candidates.into_iter().filter(|drawer| {
                authorized_node_names.get(&drawer.parent_node_id)
                    .map(|(_, room)| room == name)
                    .unwrap_or(false)
            }).collect(),
            crate::grants::GrantScope::LatticeSubtree { udc_code } => {
                let prefix = format!("{udc_code}.");
                authorized_candidates.into_iter().filter(|drawer| {
                    &drawer.udc_code == udc_code || drawer.udc_code.starts_with(&prefix)
                }).collect()
            }
            crate::grants::GrantScope::SingleRow(id) => {
                let id = id.to_string().to_uppercase();
                authorized_candidates.into_iter().filter(|drawer| {
                    drawer.id.to_uppercase() == id
                }).collect()
            }
        };
        let withheld_by_sensitivity = self.sensitivity_withheld_count_for_drawers(
            source, &frame, &authorized_candidates);

        // 7. Read the source estate using the provided recall frame.
        // Borrow estate immutably after releasing the mutable grant_stores borrow.
        let source_estate = self.registry.get(source).ok_or(GeniusLocusKitError::EstateNotOpen {
            estate_uuid: source.estate_uuid,
        })?;
        let drawers = source_estate.recall(frame, now_unix).collect_all();

        // 8. Content-level sensitivity gate. Exclude drawers whose
        // sensitivity raw value exceeds the grant's content_level.
        // Normal (0) is admitted by all grants; higher levels unlock
        // elevated (16), restricted (32), secret (48). The fail-open
        // direction (unrecognised raw → Normal).
        // Mode-4 time-aging narrows content_max to the attenuated level from
        // the custody gate; every other mode uses the grant's raw content_level.
        let content_max = effective_content_level;
        let drawers: Vec<_> = drawers
            .into_iter()
            .filter(|d| d.adjective_sensitivity().raw_value() <= content_max)
            .collect();

        // 9. Scope subtree filter — GLK primary enforcement.
        // WholeEstate is a pass-through; the other four cases narrow.
        // Dot-boundary guard for LatticeSubtree: "500" must match "500"
        // and "500.1" but NOT "5001" (same guard as the ARIA secondary filter).
        // Resolve node names for Wing/Room scope matching (Drawer stores
        // parent_node_id, not wing/room strings — node-tree integrity).
        let node_names = build_node_name_map(self.node_stores.get(source), &drawers);
        let drawers: Vec<_> = match &authorizing_grant.scope {
            crate::grants::GrantScope::WholeEstate => drawers,
            crate::grants::GrantScope::Wing(name) => {
                drawers.into_iter().filter(|d| {
                    node_names.get(&d.parent_node_id)
                        .map(|(w, _)| w == name)
                        .unwrap_or(false)
                }).collect()
            }
            crate::grants::GrantScope::Room(name) => {
                drawers.into_iter().filter(|d| {
                    node_names.get(&d.parent_node_id)
                        .map(|(_, r)| r == name)
                        .unwrap_or(false)
                }).collect()
            }
            crate::grants::GrantScope::LatticeSubtree { udc_code } => {
                let prefix = format!("{udc_code}.");
                drawers.into_iter().filter(|d| {
                    &d.udc_code == udc_code || d.udc_code.starts_with(&prefix)
                }).collect()
            }
            crate::grants::GrantScope::SingleRow(id) => {
                let id_str = id.to_string().to_uppercase();
                drawers.into_iter().filter(|d| d.id.to_uppercase() == id_str).collect()
            }
        };

        Ok(FederatedRecallResult {
            drawers,
            withheld_by_sensitivity,
            grant: authorizing_grant,
            source_handle: *source,
            requester_handle: *requested_by,
        })
    }
}
