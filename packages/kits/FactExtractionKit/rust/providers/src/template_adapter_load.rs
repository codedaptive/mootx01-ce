use fact_extraction_kit::TemplateAdapterLoad;
use model_runtime_kit::LoraRefusal;

pub(crate) fn template_adapter_load(result: Result<(), &LoraRefusal>) -> TemplateAdapterLoad {
    match result {
        Ok(()) => TemplateAdapterLoad::Loaded,
        Err(LoraRefusal::AdapterNotInstalled { .. }) => TemplateAdapterLoad::NotInstalled,
        Err(error) => TemplateAdapterLoad::Refused(error.to_string()),
    }
}

#[cfg(test)]
#[path = "template_adapter_load_tests.rs"]
mod tests;
