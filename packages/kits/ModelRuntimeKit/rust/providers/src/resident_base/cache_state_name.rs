use model_runtime_kit::ResidentStepLayout;

pub(crate) fn cache_state_name<'a>(output: &'a str, state_names: &[String]) -> &'a str {
    output.strip_prefix(ResidentStepLayout::PRESENT_PREFIX)
        .filter(|&suffix| state_names.iter().any(|state| state == suffix))
        .unwrap_or(output)
}
