use super::*;
use fact_extraction_kit::TemplateAdapterLoad;
use model_runtime_kit::LoraRefusal;

#[test]
fn template_adapter_load_mapping() {
    let absent = LoraRefusal::AdapterNotInstalled { adapter: "contact-v1".into() };
    let denied = LoraRefusal::ResourceDenied { adapter: "contact-v1".into() };
    let malformed = LoraRefusal::MalformedManifest { adapter: "contact-v1".into(), reason: "bad".into() };
    let cases = [
        (Ok(()), TemplateAdapterLoad::Loaded),
        (Err(&absent), TemplateAdapterLoad::NotInstalled),
        (Err(&denied), TemplateAdapterLoad::Refused("adapter contact-v1 does not fit the memory budget".into())),
        (Err(&malformed), TemplateAdapterLoad::Refused("adapter contact-v1 manifest is malformed: bad".into())),
    ];
    for (input, expected) in cases {
        assert_eq!(template_adapter_load(input), expected);
    }
}
