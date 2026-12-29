pub(crate) fn unsafe_link_member_reason(names: &[&str], long_lines: &[&str]) -> Option<String> {
    if names.len() != long_lines.len() {
        return Some(format!(
            "tar -tf and tar -tvf listings differ in length ({} names, {} lines)",
            names.len(),
            long_lines.len()
        ));
    }
    let mut links: Vec<Vec<String>> = Vec::new();
    for (name, line) in names.iter().zip(long_lines) {
        match line.chars().next() {
            Some('h') => return Some(format!("hard link member: {name:?}")),
            Some('l') if line.matches(" -> ").count() != 1 => {
                return Some(format!("symlink listing does not have exactly one ' -> ': {name:?}"));
            }
            Some('l') => links.push(normalised(name)),
            Some('-' | 'd') => {}
            _ => return Some(format!("member is not a file, directory or symlink: {name:?}")),
        }
    }
    names
        .iter()
        .find(|name| {
            let parts = normalised(name);
            (1..parts.len()).any(|k| links.iter().any(|link| link.as_slice() == &parts[..k]))
        })
        .map(|name| format!("member lies under a symlink member: {name:?}"))
}

fn normalised(name: &str) -> Vec<String> {
    name.split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .map(str::to_ascii_lowercase)
        .collect()
}

#[cfg(test)]
#[path = "unsafe_link_member_reason_tests.rs"]
mod tests;
