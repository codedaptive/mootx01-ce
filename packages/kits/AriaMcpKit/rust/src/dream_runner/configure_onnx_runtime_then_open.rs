//! `configure_onnx_runtime_then_open`: configures the ONNX runtime path before the dream opens its estate.

use std::path::Path;

use crate::estate_registry::EstateRegistry;

/// Configure before opening: a provisioned ONNX span encoder is built during
/// the open and loads the runtime. Federated opens use no estate directory;
/// other opens use the estate path's parent, if any.
pub(super) fn configure_onnx_runtime_then_open<'a>(
    estate_path: &'a str,
    owner: &str,
    opening: crate::estate_registry::EstateOpening,
    configure: impl FnOnce(Option<&Path>),
    open: impl FnOnce(&str, &str, crate::estate_registry::EstateOpening) -> Result<EstateRegistry, String>,
) -> Result<(EstateRegistry, Option<&'a Path>), String> {
    let fact_settings_directory = if opening.federate {
        None
    } else {
        Path::new(estate_path).parent()
    };
    configure(fact_settings_directory);
    let registry = open(estate_path, owner, opening)?;
    Ok((registry, fact_settings_directory))
}
