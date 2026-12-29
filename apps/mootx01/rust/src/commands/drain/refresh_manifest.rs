//! commands/drain/refresh_manifest.rs — `refresh_manifest`, drain's manifest refresh after the open, which closes
//! the estates when the refresh fails.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::{EstateManifestEncryption, EstateRecord};

use genius_locus_kit_migrations::refresh_current_manifest;

use super::close_estates::close_estates;
use super::manifest_refresh_line::manifest_refresh_line;

pub(super) fn refresh_manifest(
    reg: &EstateRegistry,
    record: &EstateRecord,
    encryption: EstateManifestEncryption,
    declaration: Option<EstateManifestEncryption>,
    now_millis: i64,
) -> bool {
    let refresh = refresh_current_manifest(record, None, encryption, declaration, now_millis);
    if let Some(line) = manifest_refresh_line(&refresh) {
        eprintln!("{line}");
    }
    // A failed refresh closes the estate and ends drain with exit 1, as Swift's
    // drain does (its settle throws, and `DrainCommand.drain` closes the estate
    // before rethrowing); the settled line is never written.
    if refresh.is_err() {
        close_estates(reg, &record.directory);
        return false;
    }
    true
}
