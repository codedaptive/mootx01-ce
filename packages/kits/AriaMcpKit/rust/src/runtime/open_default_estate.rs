use crate::server::{RuntimeEstate, ServerConfig};

/// Configure before opening the default estate on either transport: when an
/// ONNX span encoder is provisioned, GeniusLocusKit's open builds it, which
/// loads the runtime.
pub(super) fn open_default_estate(
    estate: RuntimeEstate,
    settings_directory: &std::path::Path,
    configure: impl FnOnce(Option<&std::path::Path>),
    open: impl FnOnce(RuntimeEstate) -> Result<ServerConfig, String>,
) -> Result<ServerConfig, String> {
    configure(Some(settings_directory));
    open(estate)
}
