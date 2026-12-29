use super::{
    TemplateAdapterChoice, TemplateAdapterLoad, TemplateAdapterLoader, TemplateAdapterPick,
    TemplateAdapterTable,
};

pub fn choose_template_adapter(
    template: &str,
    table: &TemplateAdapterTable,
    loader: &dyn TemplateAdapterLoader,
) -> TemplateAdapterChoice {
    let Some(row) = table.row(template) else {
        return TemplateAdapterChoice::Unavailable(format!("no adapter for {template}"));
    };
    let adapter_id = match (&row.pick, &row.adapter_id) {
        (TemplateAdapterPick::Base, _) | (_, None) => return TemplateAdapterChoice::ServeBase,
        (_, Some(id)) => id,
    };
    match loader.load(adapter_id) {
        TemplateAdapterLoad::Loaded => TemplateAdapterChoice::Serve(adapter_id.clone()),
        TemplateAdapterLoad::NotInstalled => {
            TemplateAdapterChoice::Unavailable(format!("adapter {adapter_id} not installed"))
        }
        TemplateAdapterLoad::Refused(reason) => TemplateAdapterChoice::Unavailable(reason),
    }
}
