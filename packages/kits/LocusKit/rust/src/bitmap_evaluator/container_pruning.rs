use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Container pruning (§ 7.9.4 step 1)
    // -----------------------------------------------------------------

    /// Whether the chain carries any filter that container pruning can
    /// act on. When false, no container can be excluded, so the recall
    /// path scans the corpus directly and pays no per-container fetch
    /// overhead for the common threshold-only chain.
    pub fn chain_has_prunable_filter(chain: &[Filter]) -> bool {
        chain.iter().any(Self::filter_is_prunable)
    }

    /// The explicit id scope a chain names: the union of every `IdIn` set
    /// found at the top level or inside an `All`, never inside an `Any` or a
    /// `Not`, where it would not bound the result. Ids are lowercased so the
    /// scope matches either UUID spelling. `None` when the chain names none.
    /// The recall candidate load is scope-first under it (spec B-11b).
    pub fn id_scope(chain: &[Filter]) -> Option<std::collections::BTreeSet<String>> {
        fn walk(fs: &[Filter], ids: &mut Option<std::collections::BTreeSet<String>>) {
            for f in fs {
                match f {
                    Filter::IdIn(set) => {
                        let acc = ids.get_or_insert_with(Default::default);
                        acc.extend(set.iter().map(|s| s.to_lowercase()));
                    }
                    Filter::All(inner) => walk(inner, ids),
                    _ => {}
                }
            }
        }
        let mut ids = None;
        walk(chain, &mut ids);
        ids
    }

    /// The wing counterpart of `id_scope`: the first `InWing` found at the top level
    /// or inside an `All`, never inside an `Any` or a `Not`, with the first `InRoom`
    /// found the same way when the chain names one. The recall candidate load is
    /// scope-first under it (spec B-11a).
    pub fn wing_scope(chain: &[Filter]) -> Option<(String, Option<String>)> {
        fn walk(fs: &[Filter], wing: &mut Option<String>, room: &mut Option<String>) {
            for f in fs {
                match f {
                    Filter::InWing(w) => { if wing.is_none() { *wing = Some(w.clone()); } }
                    Filter::InRoom(r) => { if room.is_none() { *room = Some(r.clone()); } }
                    Filter::All(inner) => walk(inner, wing, room),
                    _ => {}
                }
            }
        }
        let (mut wing, mut room) = (None, None);
        walk(chain, &mut wing, &mut room);
        wing.map(|w| (w, room))
    }

    /// Whether the chain carries any content-tier predicate (`ContentMatches`
    /// or a composition containing one). When true the recall path must load
    /// drawers at full hydration so the content body is available for the
    /// substring match. When false the no-blob structured projection is
    /// sufficient — the bitmap and structured tiers have no need for the blob.
    pub fn chain_has_content_predicate(chain: &[Filter]) -> bool {
        chain.iter().any(Self::is_content_filter)
    }

    fn filter_is_prunable(filter: &Filter) -> bool {
        match filter {
            Filter::HasFeatureFlag(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::filter_is_prunable),
            Filter::Not(f) => Self::filter_is_prunable(f),
            _ => false,
        }
    }

    /// Whether a container might hold a row that satisfies the chain,
    /// given its OR fingerprint. Returns `false` only when the chain
    /// provably cannot be satisfied by any row in the container. Sound,
    /// because the OR covers every active row, so a set bit absent
    /// from the OR is absent from every row.
    pub fn container_survives(chain: &[Filter], fingerprint: ContainerFingerprint) -> bool {
        !chain
            .iter()
            .any(|f| Self::container_provably_excludes(f, fingerprint))
    }

    /// Whether the fingerprint proves no row can satisfy this filter.
    /// Only set-bit filters yield a proof: a required bit absent from
    /// the OR is absent from every row. Threshold and value filters
    /// cannot be decided from an OR, so they never exclude a container.
    fn container_provably_excludes(filter: &Filter, fp: ContainerFingerprint) -> bool {
        match filter {
            Filter::HasFeatureFlag(flag) => {
                // Matches when (op & flag) != 0, so no row can match
                // when the operational OR shares no bit with the flag set.
                (fp.operational & *flag) == 0
            }
            // Conjunction: excluded if any conjunct is unsatisfiable.
            Filter::All(fs) => fs.iter().any(|f| Self::container_provably_excludes(f, fp)),
            // Disjunction: excluded only if every disjunct is unsatisfiable.
            Filter::Any(fs) => {
                !fs.is_empty() && fs.iter().all(|f| Self::container_provably_excludes(f, fp))
            }
            // `Not`, threshold, value, and structured filters give no
            // sound exclusion from an OR fingerprint.
            _ => false,
        }
    }
}
