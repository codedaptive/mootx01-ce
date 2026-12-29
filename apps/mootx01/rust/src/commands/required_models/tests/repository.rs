// codechi:test rit
//! commands/required_models/tests/repository.rs — the repository a required model is fetched
//! from: it follows the edition and `MOOTX01_REPO`, and a missing release tag fails naming it.

use std::path::Path;

use crate::commands::required_models::{repository, Edition, GitHubApiResponse, Outcome, RequiredModels};
use crate::test_support::required_models_fixture::{Fixture, GitHubStandIn};

/// Q1 B: an Enterprise build fetches a missing required
/// model from the EE repository, as its install scripts do; `MOOTX01_REPO`
/// overrides it; a Community build defaults to CE. The fetch is the stub
/// (no network); the sha256 pin still decides acceptance.
#[test]
fn required_model_repository_follows_the_edition() {
    // This file is shared by both editions: the build's own edition follows
    // the tree it builds in, which also cross-checks build.rs.
    let enterprise_tree = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/apple/MootFoundationModelsKit/Package.swift").is_file();
    let built = if enterprise_tree { Edition::Enterprise } else { Edition::Community };
    assert_eq!(Edition::current(), built);
    assert_eq!(repository(None, Edition::current()), built.models_repository());
    let cases = [
        (None, Edition::Enterprise, "codedaptive/mootx01-ee"),
        (None, Edition::Community, "codedaptive/mootx01-ce"),
        (Some("example/fork"), Edition::Enterprise, "example/fork"),
        (Some("example/fork"), Edition::Community, "example/fork"),
        (Some(""), Edition::Enterprise, "codedaptive/mootx01-ee"),
    ];
    for (index, (override_repo, edition, expected)) in cases.into_iter().enumerate() {
        let repo = repository(override_repo, edition);
        assert_eq!(repo, expected);
        let fixture = Fixture::new(&format!("edition-{index}"));
        assert_eq!(fixture.installer_from(Vec::new(), &repo).ensure(&fixture.package),
            Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() });
        assert_eq!(*fixture.fetches.lock().unwrap(),
            vec![format!("https://github.com/{expected}/releases/download/models-demo/demo-model.tar.gz")]);
    }
}

/// A required model whose release tag
/// (or its asset) is missing from the repository the build fetches from
/// fails with the typed `Outcome::ReleaseMissing` naming the tag and the
/// repository, and nothing else is requested: an Enterprise build never
/// falls back to the Community repository. `MOOTX01_REPO` naming CE is
/// honoured, and a Community build is unchanged. The fetch is the stub (no
/// network).
#[test]
fn a_missing_release_tag_fails_naming_the_tag_and_repository() {
    let (ee, ce) = ("codedaptive/mootx01-ee", "codedaptive/mootx01-ce");
    let missing = |repository: &str| Outcome::ReleaseMissing {
        id: "demo-model".into(), tag: "models-demo".into(), asset: "demo-model.tar.gz".into(), repository: repository.into() };
    let installed = Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() };
    // (override, edition, repositories lacking the tag, outcome, the one repository requested)
    let cases = [
        (None, Edition::Enterprise, vec![ee], missing(ee), ee),          // EE lacks it: fails, CE never asked
        (Some(ce), Edition::Enterprise, vec![ee], installed.clone(), ce), // the explicit override is honoured
        (None, Edition::Community, vec![], installed.clone(), ce),        // a CE build is unchanged
        (None, Edition::Community, vec![ce], missing(ce), ce),           // and fails the same way, EE never asked
    ];
    for (index, (override_repo, edition, lacking, expected, requested)) in cases.into_iter().enumerate() {
        let fixture = Fixture::new(&format!("missing-{index}"));
        let repo = repository(override_repo, edition);
        let tag_missing = GitHubStandIn { gh_token: Some("gh-token".into()), answers: vec![(
            format!("https://api.github.com/repos/{repo}/releases/tags/models-demo"),
            GitHubApiResponse { status: 404, location: None, body: Vec::new() })], ..GitHubStandIn::default() };
        let outcome = fixture.installer_refused(&repo, &lacking, 404, tag_missing).ensure(&fixture.package);
        assert_eq!(outcome, expected, "case {index}");
        assert_eq!(*fixture.fetches.lock().unwrap(),
            vec![format!("https://github.com/{requested}/releases/download/models-demo/demo-model.tar.gz")], "case {index}");
        if matches!(outcome, Outcome::ReleaseMissing { .. }) {
            assert!(!outcome.succeeded());
            assert!(!fixture.models.join("demo-model").exists());
            let leftovers: Vec<_> = std::fs::read_dir(&fixture.models).unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with('.')).collect();
            assert!(leftovers.is_empty(), "temporaries left: {leftovers:?}");
        }
    }
    assert_eq!(missing(ee).line(), "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) not found in \
        codedaptive/mootx01-ee; no other repository is tried (MOOTX01_REPO names another)");
    // Any other failed fetch stays an ordinary refusal with its reason.
    let fixture = Fixture::new("missing-500");
    let failing = RequiredModels { models_dir: fixture.models.clone(), payload_dirs: Vec::new(), repo: ee.into(),
        fetch: Box::new(|_, _, _| Err(super::super::models::FetchError {
            reason: "the tarball could not be fetched: the server answered 500".into(), http_status: Some(500) })),
        github: Box::new(GitHubStandIn::default()) };
    assert_eq!(failing.ensure(&fixture.package),
        Outcome::Refused { id: "demo-model".into(), reason: "the tarball could not be fetched: the server answered 500".into() });
}
