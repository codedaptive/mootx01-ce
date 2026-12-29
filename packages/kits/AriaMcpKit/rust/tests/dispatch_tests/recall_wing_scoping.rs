// codechi:test rit
//! The wing argument on memory_search, recall_precise and recall_shaped.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success};
use super::support::file_one_memory;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// memory_search / recall_precise / recall_shaped accept an optional `wing`
// argument that scopes recall to a single wing.

// MARK: – recall wing scoping — moot_memory_search

/// `moot_memory_search` without a `wing` arg must succeed unchanged.
/// Confirms the default path (no wing filter) is unchanged.
#[test]
fn memory_search_without_wing_succeeds_unchanged() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "arctic fox camouflage snow winter survival", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "arctic fox"],
    ).expect("memory_search must not throw");
    assert!(
        is_success(&result),
        "memory_search without wing must succeed; got: {result:?}"
    );
}

/// `moot_memory_search` with `wing` = "Agentic Memory" must succeed.
/// Captures land in defaultWingName ("Agentic Memory"), so the scoped
/// search must not error.
#[test]
fn memory_search_scoped_to_default_wing_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "bald eagle nest riverine habitat territory", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "bald eagle", "wing" => "Agentic Memory"],
    ).expect("memory_search with wing must not throw");
    assert!(
        is_success(&result),
        "memory_search scoped to 'Agentic Memory' must succeed; got: {result:?}"
    );
}

/// `moot_memory_search` scoped to an empty wing must succeed (no error).
/// An empty result is a valid answer — the wing filter is not an error.
#[test]
fn memory_search_scoped_to_empty_wing_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    // Content lands in "Agentic Memory". "Source Corpus" has no captures.
    file_one_memory(&registry, "grey wolf pack hierarchy social structure", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "grey wolf", "wing" => "Source Corpus"],
    ).expect("memory_search on empty wing must not throw");
    assert!(
        is_success(&result),
        "memory_search scoped to an empty wing must succeed (not error); got: {result:?}"
    );
}

// MARK: – recall wing scoping — moot_recall_precise

/// `moot_recall_precise` without `wing` must succeed unchanged.
#[test]
fn recall_precise_without_wing_succeeds_unchanged() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "black bear foraging berry season omnivore", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_recall_precise",
        &args!["query" => "black bear", "filter" => "unconfirmed"],
    ).expect("recall_precise must not throw");
    assert!(
        is_success(&result),
        "recall_precise without wing must succeed; got: {result:?}"
    );
}

/// `moot_recall_precise` with `wing` = "Agentic Memory" must succeed.
/// The wing filter is composed with the base filter via Filter::All.
#[test]
fn recall_precise_with_wing_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "mountain lion cougar puma altitude range stealth", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_recall_precise",
        &args!["query" => "mountain lion", "filter" => "unconfirmed", "wing" => "Agentic Memory"],
    ).expect("recall_precise with wing must not throw");
    assert!(
        is_success(&result),
        "recall_precise scoped to 'Agentic Memory' must succeed; got: {result:?}"
    );
}

// MARK: – recall wing scoping — moot_recall_shaped

/// `moot_recall_shaped` without `wing` must succeed unchanged.
#[test]
fn recall_shaped_without_wing_succeeds_unchanged() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "wolverine boreal forest solitary wide range", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_recall_shaped",
        &args!["query" => "wolverine", "filter" => "unconfirmed"],
    ).expect("recall_shaped must not throw");
    assert!(
        is_success(&result),
        "recall_shaped without wing must succeed; got: {result:?}"
    );
}

/// `moot_recall_shaped` with `wing` = "Agentic Memory" must succeed.
/// The wing filter is composed with the base filter via Filter::All.
#[test]
fn recall_shaped_with_wing_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "snowy owl arctic tundra silent flight prey", "wildlife");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_recall_shaped",
        &args!["query" => "snowy owl", "filter" => "unconfirmed", "wing" => "Agentic Memory"],
    ).expect("recall_shaped with wing must not throw");
    assert!(
        is_success(&result),
        "recall_shaped scoped to 'Agentic Memory' must succeed; got: {result:?}"
    );
}
