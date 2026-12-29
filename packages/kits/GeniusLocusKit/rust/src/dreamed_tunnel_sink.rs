//! The dream sink's tunnel writes (R-284; NEURONKIT_SPEC § 12.5, § 12.8, B-2).
//!
//! A REM-ALPHA candidate that passed the § 12.5 gate is written as a tunnel
//! with dreamed provenance, or, when the pair's dreamed tunnel was retired by
//! REM-OMEGA, that tunnel's retired bit is cleared under the same id. A
//! declared tunnel for the pair is never touched and blocks the write. Creates
//! and revivals use LocusKit's audited insert and unretire: each is one LocusKit
//! transaction with its own capture or mutate audit event, actor `changed_by`.
//! An audit failure leaves nothing written for that candidate and is returned
//! remapped; earlier candidates' writes stay written. Creates and revivals
//! count against one caller-supplied bound: they are B-2's bounded
//! housekeeping, next to OMEGA's retire.
//!
//! `write_dreamed_tunnels` is the method NeuronKit's `EstateDreamingSink`
//! (`DreamingProposalSink::write_dreamed_tunnels`, called by `run_cycle` in
//! `dreaming_cycle.rs`) calls for the dreaming daemon, since NeuronKit cannot
//! reach an estate itself (B-1). Twin of
//! Swift `Brain/GeniusLocusKit+writeDreamedTunnels.swift` `writeDreamedTunnels(in:_:limit:changedBy:now:)`.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::{TunnelKind, TunnelOriginClass};
use uuid::Uuid;

use crate::coordinator::{remap, EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

mod dream_gate_verdict;
mod dreamed_tunnel_candidate;
mod dreamed_tunnel_outcome;
mod dreamed_tunnel_report;
mod endpoints;
mod pair_state;

pub use dream_gate_verdict::DreamGateVerdict;
pub use dreamed_tunnel_candidate::DreamedTunnelCandidate;
pub use dreamed_tunnel_outcome::DreamedTunnelOutcome;
pub use dreamed_tunnel_report::DreamedTunnelReport;

use endpoints::endpoints;
use pair_state::{pair_state, PairState};

/// The verb name `write_dreamed_tunnels` reports in a remapped error.
const VERB: &str = "writeDreamedTunnels";
/// Label of a dreamed tunnel: the co-recall evidence that formed it.
const DREAMED_TUNNEL_LABEL: &str = "co-recall";

impl EstateCoordinator {
    /// Write the gated REM-ALPHA candidates as dreamed tunnels (R-284).
    ///
    /// Per candidate, in input order: a `NotPassed` candidate is skipped; a
    /// pair with a declared tunnel, or with a dreamed tunnel that is not
    /// retired, is left alone; a pair whose dreamed tunnel is retired has it
    /// revived through `Estate::unretire_tunnel_audited`; an unlinked pair gets
    /// one new tunnel (kind `References`, label `co-recall`, origin class
    /// `Derived`, lifecycle `Active`, dreamed provenance bit 0) between the two
    /// drawers' wings and rooms, through `Estate::add_tunnel_audited`. Each
    /// create or revival is one LocusKit transaction with LocusKit's own audit
    /// event (verb `capture` or `mutate`, actor `changed_by`) and counts toward
    /// `limit`; once `limit` writes are made, later writable candidates report
    /// `BoundReached`. Tunnels written earlier in the call are seen by later
    /// candidates, so a pair repeated in one call is written once.
    ///
    /// `now_ms` is epoch milliseconds: the created tunnel's `filed_at` and the
    /// time supplied to LocusKit's audit clock for both writes. The candidate's
    /// endpoints are two distinct drawers; the § 12.3 pairing never emits a
    /// drawer paired with itself.
    ///
    /// The call reads the estate's tunnels once, before the first candidate,
    /// and classifies every pair against that view. It assumes one dream-sink
    /// caller per estate at a time (the dreaming daemon's cycle): a tunnel
    /// written by another caller during the call is not seen.
    ///
    /// # Errors
    ///
    /// `EstateNotOpen` / `EstateQuiesced` for an unusable handle, before any
    /// read. A LocusKit read, write or audit failure is remapped to
    /// `VerbDispatchError::Verb`. An audit failure leaves nothing written for
    /// that candidate. Earlier candidates' writes stay written.
    pub fn write_dreamed_tunnels(
        &self,
        handle: &EstateHandle,
        candidates: &[DreamedTunnelCandidate],
        limit: usize,
        changed_by: &str,
        now_ms: i64,
    ) -> Result<DreamedTunnelReport, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let estate_id = Uuid::from_bytes(handle.estate_uuid);
        let fail = |e: LocusKitError| -> VerbDispatchError { remap(VERB, &estate_id.to_string(), e).into() };
        // One read of the estate's tunnels; writes below update this view.
        let mut tunnels = estate.all_tunnels().map_err(fail)?;
        let mut writes = 0usize;
        let mut outcomes = Vec::with_capacity(candidates.len());

        for candidate in candidates {
            if candidate.gate == DreamGateVerdict::NotPassed {
                outcomes.push(DreamedTunnelOutcome::GateNotPassed);
                continue;
            }
            let (a, b) = (candidate.source_drawer_id.as_str(), candidate.target_drawer_id.as_str());
            let state = pair_state(&tunnels, a, b);
            let outcome = match state {
                PairState::Declared(id) => DreamedTunnelOutcome::DeclaredTunnelPresent { tunnel_id: id },
                PairState::DreamedLive(id) => DreamedTunnelOutcome::DreamedTunnelPresent { tunnel_id: id },
                PairState::DreamedRetired(_) | PairState::Unlinked if writes >= limit => {
                    DreamedTunnelOutcome::BoundReached
                }
                PairState::DreamedRetired(id) => {
                    let revived = estate.unretire_tunnel_audited(&id, changed_by, now_ms).map_err(fail)?;
                    if let Some(slot) = tunnels.iter_mut().find(|t| t.id == id) {
                        *slot = revived;
                    }
                    writes += 1;
                    DreamedTunnelOutcome::Revived { tunnel_id: id }
                }
                PairState::Unlinked => match endpoints(estate, a, b).map_err(fail)? {
                    Err(missing) => DreamedTunnelOutcome::EndpointMissing { drawer_id: missing },
                    Ok(((source_wing, source_room), (target_wing, target_room))) => {
                        // Match Swift's uuidString spelling so both ports store and report the same id.
                        let id = candidate.new_tunnel_id.to_string().to_uppercase();
                        let mut tunnel = Tunnel::new(
                            id.clone(), source_wing, source_room, target_wing, target_room,
                            DREAMED_TUNNEL_LABEL.to_string(), changed_by.to_string(), now_ms,
                        );
                        tunnel.kind = TunnelKind::References;
                        tunnel.source_drawer_id = Some(a.to_string());
                        tunnel.target_drawer_id = Some(b.to_string());
                        // Origin class sits in operational bits 6-8; lifecycle
                        // (bits 3-5) stays 0 = Active, and the retired bit is clear.
                        tunnel.operational_bitmap = TunnelOriginClass::Derived.raw_value() << 6;
                        let tunnel = tunnel.with_dreamed_provenance();
                        let stored = estate.add_tunnel_audited(&tunnel, changed_by, now_ms).map_err(fail)?;
                        tunnels.push(stored);
                        writes += 1;
                        DreamedTunnelOutcome::Created { tunnel_id: id }
                    }
                },
            };
            outcomes.push(outcome);
        }
        Ok(DreamedTunnelReport { outcomes })
    }
}
