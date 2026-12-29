//! The required-model step's fixture, shared by the unit tests in
//! commands/required_models/tests/ and the integration targets
//! tests/integration/model_notices.rs and
//! tests/integration/required_models_credentials.rs: a demo package, its release tarball,
//! and installers whose fetch is a stub (no network).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use crate::commands::models::FetchError;
use crate::commands::required_models::{directory_digest, GitHubAccess, GitHubApiResponse, Package, Pin, RequiredModels};
use crate::core::release::sha256_hex;

use super::ScratchDir;

/// A fresh scratch directory labelled `required-models-<label>`.
pub fn tmp(label: &str) -> ScratchDir {
    let dir = ScratchDir::new(&format!("required-models-{label}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes each `(path, text)` under `dir`, creating parent directories.
pub fn write(files: &[(&str, &str)], dir: &Path) {
    for (path, text) in files {
        let target = dir.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
}

/// The demo package's files: one plain file and one directory of two.
pub const FILES: &[(&str, &str)] = &[("vocab.txt", "[PAD]\n[UNK]\n"), ("Demo.aimodel/main.mlirb", "weights"), ("Demo.aimodel/metadata.json", "{}")];

pub type Sent = (String, String, String);

#[derive(Default, Clone)]
pub struct GitHubStandIn {
    pub gh_token: Option<String>,
    pub env_token: Option<String>,
    pub answers: Vec<(String, GitHubApiResponse)>,
    pub sends: Arc<Mutex<Vec<Sent>>>,
}

impl GitHubAccess for GitHubStandIn {
    fn gh_auth_token(&self) -> Option<String> { self.gh_token.clone() }
    fn environment_value(&self, name: &str) -> Option<String> { self.env_token.clone().filter(|_| name == "GH_TOKEN") }
    fn send(&self, url: &str, accept: &str, token: &str) -> Result<GitHubApiResponse, FetchError> {
        self.sends.lock().unwrap().push((url.into(), accept.into(), token.into()));
        self.answers.iter().find(|(answered, _)| answered == url).map(|(_, response)| response.clone())
            .ok_or_else(|| format!("the stand-in has no answer for {url}").into())
    }
}

pub struct Fixture {
    pub root: ScratchDir, pub models: PathBuf, pub tarball: PathBuf, pub package: Package,
    pub fetches: Arc<Mutex<Vec<String>>>, pub sends: Arc<Mutex<Vec<Sent>>>,
}

impl Fixture {
    pub fn new(label: &str) -> Self {
        Self::with_package(label, "demo-model", "linux", "models-demo", "demo-model.tar.gz", FILES,
            &[("Demo.aimodel", true), ("vocab.txt", false)])
    }

    pub fn with_package(label: &str, id: &str, platform: &str, release_tag: &str, asset: &str, files: &[(&str, &str)], pins: &[(&str, bool)]) -> Self {
        let root = tmp(label);
        let source = root.join("asset");
        let dir = source.join(id);
        write(files, &dir);
        let tarball = root.join(asset);
        assert!(Command::new("tar").arg("-czf").arg(&tarball).arg("-C").arg(&source).arg(id).status().unwrap().success());
        let package = Package {
            id: id.into(), platform: platform.into(), release_tag: release_tag.into(), asset: asset.into(),
            sha256: sha256_hex(&tarball).unwrap(),
            pins: pins.iter().map(|(path, is_directory)| Pin {
                path: (*path).into(),
                sha256: if *is_directory { directory_digest(&dir.join(path)).unwrap() } else { sha256_hex(&dir.join(path)).unwrap() },
                is_directory: *is_directory,
            }).collect(),
        };
        Self { models: root.join("prefix/share/mootx01/models"), root, tarball, package,
            fetches: Arc::new(Mutex::new(Vec::new())), sends: Arc::new(Mutex::new(Vec::new())) }
    }

    pub fn installer(&self, payload_dirs: Vec<PathBuf>) -> RequiredModels {
        self.installer_from(payload_dirs, "example/repo")
    }

    pub fn installer_from(&self, payload_dirs: Vec<PathBuf>, repo: &str) -> RequiredModels {
        self.installer_lacking(payload_dirs, repo, &[])
    }

    pub fn installer_lacking(&self, payload_dirs: Vec<PathBuf>, repo: &str, lacking: &[&str]) -> RequiredModels {
        self.installer_with(payload_dirs, repo, lacking, 404, GitHubStandIn::default())
    }

    pub fn installer_refused(&self, repo: &str, refusing: &[&str], status: u16, stand_in: GitHubStandIn) -> RequiredModels {
        self.installer_with(Vec::new(), repo, refusing, status, stand_in)
    }

    fn installer_with(&self, payload_dirs: Vec<PathBuf>, repo: &str, refusing: &[&str], status: u16, stand_in: GitHubStandIn) -> RequiredModels {
        let tarball = self.tarball.clone();
        let fetches = Arc::clone(&self.fetches);
        let refusing: Vec<String> = refusing.iter().map(|r| format!("https://github.com/{r}/")).collect();
        RequiredModels { models_dir: self.models.clone(), payload_dirs, repo: repo.into(),
            fetch: Box::new(move |url, destination, _cap| {
                fetches.lock().unwrap().push(url.to_string());
                if refusing.iter().any(|prefix| url.starts_with(prefix.as_str())) {
                    return Err(FetchError {
                        reason: format!("the tarball could not be fetched: curl: (22) The requested URL returned error: {status}"),
                        http_status: Some(status),
                    });
                }
                std::fs::copy(&tarball, destination).map(|_| ()).map_err(|e| e.to_string().into())
            }),
            github: Box::new(GitHubStandIn { sends: Arc::clone(&self.sends), ..stand_in }) }
    }

    pub fn fetch_count(&self) -> usize { self.fetches.lock().unwrap().len() }
}
