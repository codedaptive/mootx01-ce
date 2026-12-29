use ort::session::builder::SessionBuilder;

pub(crate) struct OrtPluginRuntime<'a> {
    pub(crate) builder: &'a mut SessionBuilder,
}
