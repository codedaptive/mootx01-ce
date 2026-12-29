#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrefillInputs {
    pub(super) ids: Vec<i32>,
    pub(super) mask: Vec<i32>,
    pub(super) position: i32,
}

pub(super) fn prefill_inputs(prompt: &[u32], length: usize) -> Option<PrefillInputs> {
    if prompt.is_empty() || prompt.len() > length {
        return None;
    }
    let mut ids = prompt.iter().map(|&id| i32::try_from(id).ok()).collect::<Option<Vec<_>>>()?;
    ids.resize(length, 0);
    let mask = (0..length).map(|index| i32::from(index < prompt.len())).collect();
    Some(PrefillInputs { ids, mask, position: i32::try_from(prompt.len() - 1).ok()? })
}

#[cfg(test)]
#[path = "prefill_inputs_tests.rs"]
mod tests;
