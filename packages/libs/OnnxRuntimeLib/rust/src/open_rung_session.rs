use std::collections::BTreeMap;
use std::path::Path;

use ort::session::builder::SessionBuilder;
use ort::session::Session;

use crate::commit_refusal_class::commit_refusal_class;
use crate::list_refusal_class_from_code::list_refusal_class_from_code;
use crate::open_rung::open_rung;
use crate::{apply_provider_list, provider_lists, ComputeUnit, OpenedRung, RungError};

pub fn open_rung_session(
    unit: ComputeUnit,
    model: &Path,
    cache_dir: Option<&Path>,
    vitisai_options: &BTreeMap<String, String>,
    configure: impl Fn(SessionBuilder) -> ort::Result<SessionBuilder>,
) -> Result<OpenedRung, RungError> {
    let providers = provider_lists(unit, cache_dir, vitisai_options).map_err(RungError::Providers)?;
    open_rung(
        unit,
        providers,
        || {
            Session::builder()
                .and_then(&configure)
                .map_err(|error| (list_refusal_class_from_code(error.code()), error.to_string()))
        },
        apply_provider_list,
        |builder| builder.commit_from_file(model).map_err(|error| (commit_refusal_class(&error), error.to_string())),
    )
}

#[cfg(test)]
#[path = "open_rung_session_tests.rs"]
mod tests;
