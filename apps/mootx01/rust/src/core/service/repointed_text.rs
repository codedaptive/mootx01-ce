pub fn repointed_text(text: &str, old_exe: &str, new_exe: &str) -> Option<String> {
    let old = old_exe.to_ascii_lowercase();
    let lowered = text.to_ascii_lowercase();
    if !lowered.contains(&old) { return None; }
    let mut repointed = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, _) in lowered.match_indices(&old) {
        repointed.push_str(&text[copied..at]);
        repointed.push_str(new_exe);
        copied = at + old.len();
    }
    repointed.push_str(&text[copied..]);
    Some(repointed)
}

#[cfg(test)]
#[path = "repointed_text_tests.rs"]
mod tests;
