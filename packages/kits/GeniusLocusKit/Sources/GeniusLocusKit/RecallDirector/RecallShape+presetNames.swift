extension RecallShape {
    /// The names of every preset in the roster, in stable declaration order.
    /// This is the discoverable surface the catalog and the ARIA tool enumerate.
    ///
    /// `"balanced"` is included for completeness even though it resolves to a
    /// `nil` shape (uniform fusion) — listing it lets a
    /// caller pick "no steering" by name alongside the steered shapes.
    public static let presetNames: [String] = {
        var names: [String] = [
            "balanced",
            "precise",
            "broad",
            "lexical",
            "not_lexical",
        ]
        // Whole-record dense presets: they steer the per-signal float lanes
        // of the held whole-record providers, which exist only in this build.
        names += ["conceptual", "associative", "consensus", "ri_forward", "lsa_forward"]
        names += [
            "fast",
            "jaccard",
        ]
        // Float-lane metric presets: identical fusion to balanced, but the
        // whole-record float lane uses L2 or dot-product distance instead of
        // the default cosine.
        names += ["float-l2", "float-dot"]
        names += [
            "matrix_decayed",
            "structural",
            "temporal",
            "connection",
            "field",
            "preference",
            "anti_redundant",
        ]
        // Per-signal anti-similarity variants: same suppression shape as
        // anti_redundant (bm25/hamming at -0.5, narrow frontier) but each
        // inverts a different per-signal dense lane to FARTHEST so callers
        // can target diversity in that semantic space.
        names += ["anti_redundant_ri", "anti_redundant_lsa"]
        names += [
            "session_hybrid",
            // Multi-column matrix presets: each amplifies two matrixAware columns
            // simultaneously so both signals strengthen each other's ranking.
            "temporal_connection",
            "field_preference",
            // Column-exclusion (ablation) presets: each EXCLUDES one scoring
            // column of the matrixAware weighted score via its `signal:*` key and
            // redistributes that column's budget over the rest. They exist so a
            // harness arm can ask "what does ranking look like without this
            // column" through the ARIA verb that carries a shape (moot_recall_shaped),
            // which accepts a preset name and no inline shape.
            "no_locus",
            "no_field_fit",
            "no_matrix",
            "no_graph",
            "no_preference",
            "no_agreement",
            "no_bm25",
            "no_vector",
            // Leave the span column unscored. The
            // column is fused into nothing, so the order under `weighted` equals
            // `no_vector`'s either way; the ablation removes the column's data.
            // The name `cross_encoder` is RESERVED for the cross-encoder hook
            // (sheet §8) and is deliberately NOT in this roster: no shape
            // implements it, so the tool must reject it as
            // unknown rather than run balanced fusion under that name.
            "no_encoder",
        ]
        return names
    }()
}
