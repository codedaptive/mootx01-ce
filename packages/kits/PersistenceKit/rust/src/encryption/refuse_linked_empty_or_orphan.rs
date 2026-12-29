use std::path::Path;

use super::{refuse_empty_file_with_other_links, refuse_pre_encryption_orphan};
use crate::StorageResult;

pub(crate) fn refuse_linked_empty_or_orphan(db_path: &Path) -> StorageResult<()> {
    refuse_empty_file_with_other_links(db_path)?;
    refuse_pre_encryption_orphan(db_path)
}
