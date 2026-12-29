use std::io::{Read, Write};
use std::process::{Command, Stdio};

use super::{GitHubAccess, GitHubApiResponse};
use crate::commands::models::{copy_capped, http_status, FetchError};
use crate::core::release::CURL_TIMEOUTS;

const BODY_CAP: u64 = 1 << 20;

const WRITE_OUT: &str = "%{stderr}\nmoot-http-status %{http_code}\nmoot-redirect-url %{redirect_url}\n";

pub struct SystemGitHubAccess;

impl GitHubAccess for SystemGitHubAccess {
    fn gh_auth_token(&self) -> Option<String> {
        let output = Command::new("gh").args(["auth", "token"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        let token = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (output.status.success() && !token.is_empty()).then_some(token)
    }

    fn environment_value(&self, name: &str) -> Option<String> { std::env::var(name).ok() }

    fn send(&self, url: &str, accept: &str, token: &str) -> Result<GitHubApiResponse, FetchError> {
        if !is_github_url(url) {
            return Err(format!("{url} is not a GitHub https URL").into());
        }
        let mut child = Command::new("curl")
            .args(["-q", "--proto", "=https", "-sS", "--max-filesize", &BODY_CAP.to_string()])
            .args(CURL_TIMEOUTS)
            .args(["-H", "@-", "-H", &format!("Accept: {accept}"), "--write-out", WRITE_OUT])
            .arg(url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
            .map_err(|e| FetchError::from(format!("cannot run curl: {e}")))?;
        let (Some(mut stdin), Some(mut stdout), Some(mut stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            let _ = child.kill();
            return Err("curl's pipes could not be opened".to_string().into());
        };
        let written = stdin.write_all(format!("Authorization: token {token}\n").as_bytes());
        drop(stdin);
        let errors = std::thread::spawn(move || { let mut text = String::new(); let _ = stderr.read_to_string(&mut text); text });
        let mut body = Vec::new();
        let copied = copy_capped(&mut stdout, &mut body, BODY_CAP);
        drop(stdout);
        if written.is_err() || copied.is_err() { let _ = child.kill(); }
        let status = child.wait().map_err(|e| FetchError::from(format!("curl did not finish: {e}")))?;
        let (errors, code) = http_status(&errors.join().unwrap_or_default());
        written.map_err(|e| format!("the token could not be handed to curl: {e}"))?;
        copied?;
        let (errors, location) = redirect_url(&errors);
        if !status.success() { return Err(errors.trim().to_string().into()); }
        match code.as_deref().and_then(|code| code.parse::<u16>().ok()).filter(|code| *code != 0) {
            Some(status) => Ok(GitHubApiResponse { status, location, body }),
            None => Err("the GitHub API gave no answer".to_string().into()),
        }
    }
}

pub(super) fn is_github_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') { return false; }
    match authority.split_once(':') {
        Some((host, port)) => host == "api.github.com" && port == "443",
        None => authority == "api.github.com",
    }
}

fn redirect_url(stderr: &str) -> (String, Option<String>) {
    let mut rest = Vec::new();
    let mut location = None;
    for line in stderr.lines() {
        match line.strip_prefix("moot-redirect-url") {
            Some(target) => location = Some(target.trim().to_string()).filter(|target| !target.is_empty()),
            None => rest.push(line),
        }
    }
    (rest.join("\n"), location)
}
