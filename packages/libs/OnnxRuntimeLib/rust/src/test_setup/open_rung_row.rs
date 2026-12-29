use crate::provider_platform::ProviderPlatform;
use crate::{ComputeUnit, ListRefusalClass, OnnxRuntimeError, RungError};

pub(crate) struct OpenRungRow {
    pub(crate) label: &'static str,
    pub(crate) platform: ProviderPlatform,
    pub(crate) unit: ComputeUnit,
    pub(crate) carried: &'static [&'static str],
    pub(crate) base_refusals: &'static [(usize, ListRefusalClass, &'static str)],
    pub(crate) apply_refusals: Vec<(&'static str, OnnxRuntimeError)>,
    pub(crate) commit_refusals: &'static [(&'static str, ListRefusalClass, &'static str)],
    pub(crate) expected: Result<(&'static str, Vec<&'static str>), RungError>,
    pub(crate) base_calls: usize,
    pub(crate) applied: &'static [&'static str],
    pub(crate) committed: &'static [&'static str],
}

pub(crate) fn open_rung_row(
    label: &'static str,
    platform: ProviderPlatform,
    unit: ComputeUnit,
    carried: &'static [&'static str],
) -> OpenRungRow {
    OpenRungRow {
        label, platform, unit, carried,
        base_refusals: &[],
        apply_refusals: vec![],
        commit_refusals: &[],
        expected: Err(RungError::Failed { unit, refusals: vec![] }),
        base_calls: 1,
        applied: &[],
        committed: &[],
    }
}
