use super::GitHubApiResponse;
use crate::commands::models::FetchError;

pub trait GitHubAccess {
    /// gh's token; None when gh is not installed, not logged in, or prints nothing.
    fn gh_auth_token(&self) -> Option<String>;
    fn environment_value(&self, name: &str) -> Option<String>;
    /// One https GET to a GitHub host carrying `Authorization: token <token>` and `Accept: <accept>`,
    /// not following redirects; the body is capped at 1 MiB.
    fn send(&self, url: &str, accept: &str, token: &str) -> Result<GitHubApiResponse, FetchError>;
}
