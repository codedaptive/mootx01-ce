// codechi:test zut

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::commands::models::FetchError;
use crate::commands::required_models::{CredentialedFetch, GitHubApiResponse, Outcome, Package, RequiredModels};
use crate::test_support::required_models_fixture::{GitHubStandIn, Sent};

#[test]
fn fetch_with_credentials_asks_the_github_api_with_the_chosen_token() {
    let tag = "https://api.github.com/repos/codedaptive/mootx01-ee/releases/tags/models-demo";
    let asset = "https://api.github.com/repos/codedaptive/mootx01-ee/releases/assets/7";
    let storage = "https://objects.githubusercontent.com/demo-model.tar.gz?signature=1";
    let json = "application/vnd.github+json";
    let octet = "application/octet-stream";
    let release: &[u8] = br#"{"assets":[{"name":"other.tar.gz","id":3},{"name":"demo-model.tar.gz","id":7}]}"#;
    let answer = |status: u16, location: Option<&str>, body: &[u8]| GitHubApiResponse { status, location: location.map(Into::into), body: body.to_vec() };
    let published = || vec![(tag.to_string(), answer(200, None, release)), (asset.to_string(), answer(302, Some(storage), b""))];
    let sent = |url: &str, accept: &str, token: &str| (url.to_string(), accept.to_string(), token.to_string());
    let err = |reason: &str, http_status: Option<u16>| Err(FetchError { reason: reason.into(), http_status });
    let cases: Vec<(Option<&str>, Option<&str>, Vec<(String, GitHubApiResponse)>, Result<CredentialedFetch, FetchError>, Vec<Sent>, Vec<&str>)> = vec![
        (None, None, published(), Ok(CredentialedFetch::NoCredentials), vec![], vec![]),
        (None, Some(" \n"), published(), Ok(CredentialedFetch::NoCredentials), vec![], vec![]),
        (Some("gh-token"), Some("env-token"), published(), Ok(CredentialedFetch::Fetched),
            vec![sent(tag, json, "gh-token"), sent(asset, octet, "gh-token")], vec![storage]),
        (Some("  \n"), Some("env-token"), published(), Ok(CredentialedFetch::Fetched),
            vec![sent(tag, json, "env-token"), sent(asset, octet, "env-token")], vec![storage]),
        (Some("gh-token"), None, vec![(tag.into(), answer(404, None, b""))], Ok(CredentialedFetch::Missing),
            vec![sent(tag, json, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(200, None, br#"{"assets":[{"name":"other.tar.gz","id":3}]}"#))],
            Ok(CredentialedFetch::Missing), vec![sent(tag, json, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(500, None, b""))],
            err("the release could not be read through the GitHub API: the server answered 500", Some(500)),
            vec![sent(tag, json, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(200, None, b"not json"))],
            err("the release's JSON from the GitHub API could not be read", None), vec![sent(tag, json, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(200, None, release)), (asset.into(), answer(200, None, b"bytes"))],
            err("the release asset could not be fetched through the GitHub API: the server answered 200", Some(200)),
            vec![sent(tag, json, "gh-token"), sent(asset, octet, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(200, None, release)), (asset.into(), answer(404, None, b""))],
            Ok(CredentialedFetch::Missing), vec![sent(tag, json, "gh-token"), sent(asset, octet, "gh-token")], vec![]),
        (Some("gh-token"), None, vec![(tag.into(), answer(401, None, b""))], Ok(CredentialedFetch::CredentialsRefused),
            vec![sent(tag, json, "gh-token")], vec![]),
    ];
    let package = Package {
        id: "demo-model".into(), platform: "linux".into(), release_tag: "models-demo".into(), asset: "demo-model.tar.gz".into(),
        sha256: "0".repeat(64), pins: Vec::new(),
    };
    for (index, (gh, env, answers, expected, sends, fetches)) in cases.into_iter().enumerate() {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let fetched = Arc::new(Mutex::new(Vec::<String>::new()));
        let fetch_log = Arc::clone(&fetched);
        let installer = RequiredModels {
            models_dir: PathBuf::from("unused"), payload_dirs: Vec::new(), repo: "codedaptive/mootx01-ee".into(),
            fetch: Box::new(move |url, _, _| { fetch_log.lock().unwrap().push(url.to_string()); Ok(()) }),
            github: Box::new(GitHubStandIn { gh_token: gh.map(Into::into), env_token: env.map(Into::into), answers, sends: Arc::clone(&recorded) }),
        };
        assert_eq!(installer.fetch_with_credentials(&package, Path::new("unused")), expected, "case {index}");
        assert_eq!(*recorded.lock().unwrap(), sends, "case {index}");
        assert_eq!(*fetched.lock().unwrap(), fetches, "case {index}");
    }
    assert_eq!(Outcome::ReleaseUnauthorized { id: "demo-model".into(), tag: "models-demo".into(), asset: "demo-model.tar.gz".into(),
        repository: "codedaptive/mootx01-ee".into() }.line(),
        "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or missing in codedaptive/mootx01-ee \
        (private repo? log in with gh or set GH_TOKEN); no other repository is tried");
    assert_eq!(Outcome::ReleaseCredentialsRefused { id: "demo-model".into(), tag: "models-demo".into(), asset: "demo-model.tar.gz".into(),
        repository: "codedaptive/mootx01-ee".into() }.line(),
        "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or missing in codedaptive/mootx01-ee \
        (credentials were refused); no other repository is tried");
}

#[test]
fn is_github_url_accepts_only_the_github_api_host_over_https() {
    let cases = [
        ("https://api.github.com/repos/o/r/releases/tags/t", true),
        ("https://api.github.com:443/repos/o/r/releases/assets/1", true),
        ("http://api.github.com/repos/o/r", false),
        ("https://objects.githubusercontent.com/x", false),
        ("https://evil.example/x", false),
        ("https://github.com/o/r", false),
        ("https://user@api.github.com/x", false),
        ("https://user:pw@api.github.com/x", false),
        ("https://api.github.com:8443/x", false),
        ("https://api.github.com:0443/x", false),
        ("https://api.github.com:/x", false),
        ("https://@api.github.com/x", false),
        ("https://api.github.com.evil.example/x", false),
        ("https://api.github.com/\u{0301}", true),
        ("https://api.github.com:\u{0301}443/x", false),
        ("https://api.github.com#\u{0301}", true),
    ];
    for (url, expected) in cases {
        assert_eq!(crate::commands::required_models::system_github_access::is_github_url(url), expected, "{url}");
    }
}
