use std::path::Path;

use super::refusal::Refusal;
use super::{CredentialedFetch, Package, RequiredModels, MAXIMUM_ARCHIVE_BYTES};
use crate::commands::models::FetchError;

const REDIRECTS: [u16; 5] = [301, 302, 303, 307, 308];

impl RequiredModels {
    pub(super) fn after_anonymous_failure(&self, package: &Package, destination: &Path, error: FetchError) -> Result<(), Refusal> {
        if !matches!(error.http_status, Some(401 | 404)) { return Err(error.reason.into()); }
        let (tag, asset, repository) = (package.release_tag.clone(), package.asset.clone(), self.repo.clone());
        match self.fetch_with_credentials(package, destination) {
            Ok(CredentialedFetch::Fetched) => Ok(()),
            Ok(CredentialedFetch::NoCredentials) => Err(Refusal::ReleaseUnauthorized { tag, asset, repository }),
            Ok(CredentialedFetch::Missing) => Err(Refusal::ReleaseMissing { tag, asset, repository }),
            Ok(CredentialedFetch::CredentialsRefused) => Err(Refusal::ReleaseCredentialsRefused { tag, asset, repository }),
            Err(error) => Err(error.reason.into()),
        }
    }

    pub(super) fn fetch_with_credentials(&self, package: &Package, destination: &Path) -> Result<CredentialedFetch, FetchError> {
        let Some(token) = self.token() else { return Ok(CredentialedFetch::NoCredentials) };
        let releases = format!("https://api.github.com/repos/{}/releases", self.repo);
        let release = self.github.send(&format!("{releases}/tags/{}", package.release_tag), "application/vnd.github+json", &token)?;
        match release.status {
            200 => {}
            401 => return Ok(CredentialedFetch::CredentialsRefused),
            404 => return Ok(CredentialedFetch::Missing),
            status => return Err(FetchError {
                reason: format!("the release could not be read through the GitHub API: the server answered {status}"),
                http_status: Some(status),
            }),
        }
        let Some(id) = asset_id(&release.body, &package.asset)? else { return Ok(CredentialedFetch::Missing) };
        let answer = self.github.send(&format!("{releases}/assets/{id}"), "application/octet-stream", &token)?;
        match answer.location {
            Some(location) if REDIRECTS.contains(&answer.status) => {
                (self.fetch)(&location, destination, MAXIMUM_ARCHIVE_BYTES)?;
                Ok(CredentialedFetch::Fetched)
            }
            _ if answer.status == 404 => Ok(CredentialedFetch::Missing),
            _ => Err(FetchError {
                reason: format!("the release asset could not be fetched through the GitHub API: the server answered {}", answer.status),
                http_status: Some(answer.status),
            }),
        }
    }

    fn token(&self) -> Option<String> {
        let present = |value: Option<String>| value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        present(self.github.gh_auth_token()).or_else(|| present(self.github.environment_value("GH_TOKEN")))
    }
}

#[derive(serde::Deserialize)]
struct Release { assets: Vec<Asset> }

#[derive(serde::Deserialize)]
struct Asset { id: i64, name: String }

fn asset_id(body: &[u8], asset: &str) -> Result<Option<i64>, FetchError> {
    let release: Release = serde_json::from_slice(body)
        .map_err(|_| FetchError::from("the release's JSON from the GitHub API could not be read".to_string()))?;
    Ok(release.assets.into_iter().find(|entry| entry.name == asset).map(|entry| entry.id))
}
