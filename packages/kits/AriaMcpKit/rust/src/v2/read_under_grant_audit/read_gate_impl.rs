//! `ReadGate`'s constructor and its per-lookup admission of drawers.

use std::collections::{BTreeMap, BTreeSet};

use locus_kit::drawer::Drawer;
use locus_kit::id_binding::id_key;
use uuid::Uuid;

use super::{admit, ReadGate, ReadUnderGrantCandidate};

impl ReadGate {
    /// A gate for one read. `live` is whether a grant lifts this read's
    /// ceiling; without one nothing is audited and every drawer passes.
    pub fn new(estate: Uuid, grant: Option<Uuid>, live: bool) -> Self {
        Self { estate, grant, live, decided: BTreeMap::new() }
    }

    /// `drawers` in input order without the ones that may not be served.
    /// Under a live grant each restricted or secret drawer not yet decided is
    /// audited through `write`, once per id, in input order; a drawer whose
    /// audit fails now or failed in an earlier call is dropped, and each new
    /// failure's line goes to stderr. Normal and elevated drawers are never
    /// audited.
    pub fn admit_drawers(
        &mut self,
        drawers: Vec<Drawer>,
        write: impl FnMut(&ReadUnderGrantCandidate) -> Result<(), ()>,
    ) -> Vec<Drawer> {
        if !self.live {
            return drawers;
        }
        let mut seen = BTreeSet::new();
        let undecided: Vec<ReadUnderGrantCandidate> = drawers.iter().map(ReadUnderGrantCandidate::from)
            .filter(|candidate| {
                let key = id_key(&candidate.id);
                !self.decided.contains_key(&key) && seen.insert(key)
            })
            .collect();
        let admission = admit(&undecided, self.estate, self.grant, write);
        for line in &admission.lines {
            eprintln!("{line}");
        }
        for candidate in &undecided {
            self.decided.insert(id_key(&candidate.id), !admission.failed_ids.contains(&candidate.id));
        }
        drawers.into_iter().filter(|drawer| !self.failed(&drawer.id)).collect()
    }

    /// `admit_drawers` one drawer at a time, in order, stopping once `limit`
    /// drawers are served, so a limit counts served drawers and no drawer
    /// after the limit is audited.
    pub fn admit_up_to(
        &mut self,
        drawers: impl IntoIterator<Item = Drawer>,
        limit: usize,
        mut write: impl FnMut(&ReadUnderGrantCandidate) -> Result<(), ()>,
    ) -> Vec<Drawer> {
        let mut served = Vec::new();
        for drawer in drawers {
            if served.len() >= limit {
                break;
            }
            served.extend(self.admit_drawers(vec![drawer], &mut write));
        }
        served
    }

    /// Whether `id`'s audit failed in this read.
    pub fn failed(&self, id: &str) -> bool {
        self.decided.get(&id_key(id)) == Some(&false)
    }
}
