//! `relative_md_path`: the relative path from a source folder to a target vault path.

/// Compute the relative path from a source folder to a target vault path.
pub(in crate::obsidian_adapter) fn relative_md_path(source_folder: &str, target_path: &str) -> String {
    if source_folder.is_empty() {
        // Source is at vault root — target path IS the relative path.
        return target_path.to_owned();
    }

    let source_parts: Vec<&str> = source_folder.split('/').collect();
    let target_parts: Vec<&str> = target_path.split('/').collect();

    // Find common prefix depth.
    let mut common = 0;
    while common < source_parts.len()
        && common < target_parts.len()
        && source_parts[common] == target_parts[common]
    {
        common += 1;
    }

    // Climb from source to common ancestor, then descend to target.
    let up_count = source_parts.len() - common;
    let mut components: Vec<&str> = vec![".."; up_count];
    components.extend_from_slice(&target_parts[common..]);
    components.join("/")
}
