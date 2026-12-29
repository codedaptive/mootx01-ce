use super::*;

/// The template library of the selector package the estate's settings name
/// (`fact_extraction.selector_package` in `config.json`), `Ok(None)` when none
/// is configured. The settings directory is the one `serve` reads: the
/// estate's own directory for a transient estate, the configuration directory
/// otherwise.
pub(super) fn installed_template_library(record: &EstateRecord) -> Result<Option<fact_extraction_kit::FactTemplateLibrary>, StepCause> {
    let settings = if record.kind == EstateRecordKind::Transient {
        record.directory.clone()
    } else {
        EstateCatalog::configuration_directory()
    };
    // The one config reader activation uses, so a file it refuses (unreadable, not well formed, a
    // repeated key) and a selector that is not an existing directory are refused here too, with
    // the same message text in both ports. Both AriaMcpKit functions return a
    // bare `&'static str`, so their refusals are labelled owner text.
    let config = aria_mcp::runtime::read_fact_config(&settings)
        .map_err(|text| StepCause::owner_text("AriaMcpKit runtime::read_fact_config", text.to_string()))?;
    let Some(path) = aria_mcp::runtime::fact_selector_package(config.as_ref())
        .map_err(|text| StepCause::owner_text("AriaMcpKit runtime::fact_selector_package", text.to_string()))?
        else { return Ok(None) };
    fact_extraction_kit_providers::selector_package::installed_template_library(&path).map(Some)
        .map_err(|text| StepCause::owner_text("FactExtractionKit selector_package::installed_template_library", text))
}
