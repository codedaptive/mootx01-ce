// codechi:test rit
// Past 150 lines: the two shared-vector cases, every vector classified as declared and the fixture covering every class; the second guards the first.
use super::*;

// ─── Tests: the shared vectors through the real store ────────────────────────

/// Each fixture vector, alone in its own estate, is classified as the fixture says, with
/// the action and magic/format bytes the frame implies. The parser's negative cases
/// (bounds, truncation, non-finite values, UTF-8, ordering, duplicates, dense indices,
/// identity, seed, trailing bytes) are fixture rows, so this test covers them.
#[test]
fn every_shared_vector_classifies_as_declared() {
    let vectors = load_vectors();
    assert!(!vectors.is_empty(), "the fixture carries no vectors");
    let mut failures = Vec::new();
    for vector in &vectors {
        let est = open_estate("vector");
        seed_counts(
            &est,
            &vector.model_id,
            &vector.model_version,
            vector.counts.clone(),
        );
        let report = est
            .store
            .inspect_retired_legacy_counts()
            .expect("inspect a one-row estate");
        let Some(obs) = find(&report, &vector.model_id, &vector.model_version) else {
            failures.push(format!("{}: no observation for its key", vector.name));
            continue;
        };

        let class = format!("{:?}", obs.classification);
        if obs.classification != classification_variant(&vector.classification) {
            failures.push(format!(
                "{}: classification {class}, fixture says {}",
                vector.name, vector.classification
            ));
        }
        let reason = format!("{:?}", obs.reason);
        if !vector.reason.is_empty() && obs.reason != reason_variant(&vector.reason) {
            failures.push(format!(
                "{}: reason {reason}, fixture says {}",
                vector.name, vector.reason
            ));
        }
        let want_action = if vector.is_owned() {
            CorpusCountsUpgradeAction::WouldDelete
        } else {
            CorpusCountsUpgradeAction::Unchanged
        };
        if obs.action != want_action {
            failures.push(format!(
                "{}: action {:?}, expected {want_action:?}",
                vector.name, obs.action
            ));
        }
        if obs.reference_count != 0 || obs.retired_basis_row_count != 0 {
            failures.push(format!(
                "{}: references {} and basis rows {}, expected 0 and 0",
                vector.name, obs.reference_count, obs.retired_basis_row_count
            ));
        }

        // The magic is the first up-to-four bytes, lowercase hex. The format is the fifth byte.
        let want_magic = hex_lower(&vector.counts[..vector.counts.len().min(4)]);
        if obs.magic_hex != want_magic {
            failures.push(format!(
                "{}: magic_hex {}, the bytes say {want_magic}",
                vector.name, obs.magic_hex
            ));
        }
        let want_format = vector.counts.get(4).copied();
        if obs.format_version != want_format {
            failures.push(format!(
                "{}: format_version {:?}, the bytes say {want_format:?}",
                vector.name, obs.format_version
            ));
        }
        // Every same-key negative variant also drives deletion in its own estate.
        // This prevents the distinct-key multirow test from hiding malformed variants.
        let before = snapshot(&est.base);
        let deletion = est
            .store
            .delete_retired_legacy_counts()
            .expect("vector delete");
        let deleted_obs = must_find(&deletion, &vector.model_id, &vector.model_version);
        assert_eq!(
            deleted_obs.classification,
            classification_variant(&vector.classification),
            "{}",
            vector.name
        );
        let expected_action = if vector.is_owned() {
            CorpusCountsUpgradeAction::Deleted
        } else {
            CorpusCountsUpgradeAction::Unchanged
        };
        assert_eq!(deleted_obs.action, expected_action, "{}", vector.name);
        let expected_rows = if vector.is_owned() {
            without_counts_keys(&before, &[(&vector.model_id, &vector.model_version)])
        } else {
            before
        };
        assert_eq!(
            snapshot(&est.base),
            expected_rows,
            "{}: deletion must preserve every unrelated raw row",
            vector.name
        );

        // An owned class must be a stock frame: its magic is RICT or LSAC and its format is 1.
        if let Some(magic) = stock_frame_magic(&vector.classification) {
            if want_magic != magic || want_format != Some(1) {
                failures.push(format!(
                    "{}: owned frame must be {magic} with format 1, bytes are {want_magic} with {want_format:?}",
                    vector.name
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} shared vector(s) disagree with the upgrade classifier:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// The fixture must cover every class the upgrade has to tell apart, so the per-vector
/// test above cannot pass on a fixture that never exercised a class.
#[test]
fn fixture_covers_every_class_the_upgrade_must_tell_apart() {
    let vectors = load_vectors();
    let mut missing: Vec<String> = Vec::new();

    for (classification, model_id) in [("OwnedRetiredRI", RI_ID), ("OwnedRetiredLSA", LSA_ID)] {
        if !vectors.iter().any(|v| {
            v.classification == classification
                && v.model_id == model_id
                && v.model_version == RETIRED_VERSION
        }) {
            missing.push(format!("{classification} at {model_id}@{RETIRED_VERSION}"));
        }
    }
    for reason in [
        "CurrentGeneration",
        "UnsupportedIdentity",
        "UnsupportedFormat",
        "Sentinel",
        "SeedMismatch",
        "IdentityMismatch",
    ] {
        if !vectors.iter().any(|v| v.reason == reason) {
            missing.push(format!("a vector with reason {reason}"));
        }
    }
    let malformed = vectors
        .iter()
        .filter(|v| v.reason == "MalformedFrame")
        .count();
    if malformed < MIN_MALFORMED_VECTORS {
        missing.push(format!(
            "at least {MIN_MALFORMED_VECTORS} MalformedFrame vectors, found {malformed}"
        ));
    }
    for model_id in ["ppmi-v1", "nmf-v1"] {
        if !vectors.iter().any(|v| v.model_id == model_id) {
            missing.push(format!("a {model_id} row"));
        }
    }
    // The custom-model case: a row under another key carrying the stock RI bytes. It must
    // be preserved, because the key and the embedded identity decide, not the bytes alone.
    let ri_stock = stock(&vectors, "OwnedRetiredRI", RI_ID);
    if !vectors
        .iter()
        .any(|v| v.counts == ri_stock.counts && v.key() != ri_stock.key())
    {
        missing.push("a row under another key carrying the stock RI bytes".to_string());
    }
    assert!(missing.is_empty(), "the fixture is missing: {missing:?}");
}
