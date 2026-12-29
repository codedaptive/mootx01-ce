//! `served_community_handler_for`: the community tool handler a serve hands
//! the runtime; built with `amk-community-hook`.
//!
//! The no-handler arm's test is in
//! tests/integration/served_community_handler_for/served_community_handler_for.rs
//! (built only with `amk-community-hook`). No test covers the creation-failure
//! arm.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aria_mcp::community_handler::CommunityToolHandler;

use crate::community::served_community_handler::ServedCommunityHandler;

/// The handler over the estate at `database_path`, keeping its sidecars in
/// `layout_dir`, when the serve is the resident on-disk SQLite serve, else
/// `None`: the stdio, in-memory and PostgreSQL serves get no handler and
/// `layout_dir` is not touched. For the resident serve `layout_dir` is created
/// first, so it exists when the runtime attaches the estate; a folder that
/// cannot be created is returned with its io error.
pub fn served_community_handler_for(
    serve_is_resident_on_disk: bool,
    database_path: &Path,
    layout_dir: &Path,
) -> Result<Option<Arc<dyn CommunityToolHandler>>, (PathBuf, io::Error)> {
    if !serve_is_resident_on_disk {
        return Ok(None);
    }
    if let Err(error) = std::fs::create_dir_all(layout_dir) {
        return Err((layout_dir.to_path_buf(), error));
    }
    Ok(Some(Arc::new(ServedCommunityHandler::new(
        layout_dir.to_path_buf(),
        database_path.to_path_buf(),
    ))))
}
