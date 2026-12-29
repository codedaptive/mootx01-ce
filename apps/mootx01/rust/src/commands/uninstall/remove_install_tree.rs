use std::io::Write;
use std::path::Path;

use super::remove_placed_binary;

pub(super) fn remove_install_tree(tree: Option<&Path>, err: &mut impl Write) -> String {
    let Some(tree) = tree else {
        return "  ⓘ Found no absolute home directory; no install tree was removed.".to_string();
    };
    match remove_placed_binary(tree) {
        Ok(left) => {
            for path in left {
                let _ = writeln!(err, "warning: left {}: a directory, not a launcher mootx01 placed", path.display());
            }
            "  ✓ Removed placed binaries and PATH entries.".to_string()
        }
        Err(e) => format!("  ✗ Could not remove placed binary: {e}"),
    }
}
