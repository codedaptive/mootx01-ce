pub(super) fn kept_prefix(cached: &[u32], prompt: &[u32]) -> usize {
    let limit = cached.len().min(prompt.len().saturating_sub(1));
    let common = cached.iter().zip(prompt).take(limit).take_while(|(held, fed)| held == fed).count();
    if common > prompt.len() - common { common } else { 0 }
}

#[cfg(test)]
#[path = "kept_prefix_tests.rs"]
mod tests;
