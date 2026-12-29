/// Resolve the installed sibling executable and the child limits from the product settings.
pub(crate) fn mootai_child_configuration(
    settings: &moot_product_identity::settings::ProductSettings,
    executable: &std::path::Path,
) -> (std::path::PathBuf, model_runtime_kit::mootai_child::MootAIChildLimits) {
    (
        moot_product_identity::installed_share::mootai_executable(executable),
        model_runtime_kit::mootai_child::MootAIChildLimits::new(
            settings.mootai_idle_seconds,
            settings.mootai_maximum_requests,
        ),
    )
}
