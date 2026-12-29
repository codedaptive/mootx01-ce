use crate::{SchemaUpgradePath, SUPPORTED_UPGRADE_FLOOR};
use locus_kit::schema::SCHEMA_VERSION;

pub fn upgrade_path(stored_version: i32) -> SchemaUpgradePath {
    match stored_version {
        0 => SchemaUpgradePath::Fresh,
        SUPPORTED_UPGRADE_FLOOR | 19 | 20 | 21 | 22 | 23 | 24 => SchemaUpgradePath::Upgrade { from: stored_version },
        SCHEMA_VERSION => SchemaUpgradePath::Current,
        other => SchemaUpgradePath::Unsupported { found: other },
    }
}
