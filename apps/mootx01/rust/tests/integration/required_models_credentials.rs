// codechi:test zit

use mootx01_cli::commands::required_models::{GitHubApiResponse, Outcome};
use mootx01_cli::test_support::required_models_fixture::{Fixture, GitHubStandIn};

#[test]
fn an_anonymous_404_without_credentials_is_reported_unauthorized_or_missing() {
    let fixture = Fixture::new("no-credentials");
    let ee = "codedaptive/mootx01-ee";
    let outcome = fixture.installer_lacking(Vec::new(), ee, &[ee]).ensure(&fixture.package);
    assert_eq!(outcome.line(), "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or \
        missing in codedaptive/mootx01-ee (private repo? log in with gh or set GH_TOKEN); no other repository is tried");
}

#[test]
fn an_anonymous_401_or_404_is_retried_once_through_the_github_api() {
    let ee = "codedaptive/mootx01-ee";
    let anonymous = "https://github.com/codedaptive/mootx01-ee/releases/download/models-demo/demo-model.tar.gz";
    let tag = "https://api.github.com/repos/codedaptive/mootx01-ee/releases/tags/models-demo";
    let asset = "https://api.github.com/repos/codedaptive/mootx01-ee/releases/assets/7";
    let storage = "https://objects.githubusercontent.com/demo-model.tar.gz?signature=1";
    let json = "application/vnd.github+json";
    let octet = "application/octet-stream";
    let release = br#"{"assets":[{"name":"other.tar.gz","id":3},{"name":"demo-model.tar.gz","id":7}]}"#.to_vec();
    let answer = |status: u16, location: Option<&str>, body: &[u8]| GitHubApiResponse { status, location: location.map(Into::into), body: body.to_vec() };
    let published = vec![(tag.to_string(), answer(200, None, &release)), (asset.to_string(), answer(302, Some(storage), b""))];
    let stand_in = |gh: Option<&str>, env: Option<&str>, answers: Vec<(String, GitHubApiResponse)>| GitHubStandIn {
        gh_token: gh.map(Into::into), env_token: env.map(Into::into), answers, ..GitHubStandIn::default() };
    let unauthorized = Outcome::ReleaseUnauthorized { id: "demo-model".into(), tag: "models-demo".into(), asset: "demo-model.tar.gz".into(), repository: ee.into() };
    let missing = Outcome::ReleaseMissing { id: "demo-model".into(), tag: "models-demo".into(), asset: "demo-model.tar.gz".into(), repository: ee.into() };
    let installed = Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() };
    let refused = Outcome::Refused { id: "demo-model".into(), reason: "the tarball could not be fetched: curl: (22) The requested URL returned error: 500".into() };
    let sent = |url: &str, accept: &str, token: &str| (url.to_string(), accept.to_string(), token.to_string());
    let cases = [
        (401, stand_in(None, None, published.clone()), unauthorized, vec![], vec![anonymous]),
        (404, stand_in(Some("gh-token"), None, vec![(tag.into(), answer(404, None, b""))]), missing,
            vec![sent(tag, json, "gh-token")], vec![anonymous]),
        (500, stand_in(Some("gh-token"), None, published.clone()), refused, vec![], vec![anonymous]),
        (404, stand_in(Some("gh-token"), Some("env-token"), published), installed,
            vec![sent(tag, json, "gh-token"), sent(asset, octet, "gh-token")], vec![anonymous, storage]),
    ];
    for (index, (status, github, expected, sends, fetches)) in cases.into_iter().enumerate() {
        let fixture = Fixture::new(&format!("credentials-{index}"));
        let outcome = fixture.installer_refused(ee, &[ee], status, github).ensure(&fixture.package);
        assert_eq!(outcome, expected, "case {index}");
        assert_eq!(*fixture.sends.lock().unwrap(), sends, "case {index}");
        assert_eq!(*fixture.fetches.lock().unwrap(), fetches, "case {index}");
    }
}
