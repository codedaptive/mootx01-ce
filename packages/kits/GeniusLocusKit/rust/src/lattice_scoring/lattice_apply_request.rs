// lattice_scoring/lattice_apply_request.rs — LatticeApplyRequest, one requested filing apply.

#[derive(Clone, Debug)]
pub struct LatticeApplyRequest { pub result_id: String, pub source_id: String,
    pub expected_source_revision_digest: String }
