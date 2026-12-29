use crate::{ComputeUnit, ListRefusal, ListRefusalClass, OnnxRuntimeError, OpenedRung, ProviderList, RungError, RungProviders};

pub(crate) fn open_rung<B, S>(
    unit: ComputeUnit,
    providers: RungProviders,
    base: impl Fn() -> Result<B, (ListRefusalClass, String)>,
    apply: impl Fn(B, &ProviderList) -> Result<B, OnnxRuntimeError>,
    commit: impl Fn(B) -> Result<S, (ListRefusalClass, String)>,
) -> Result<OpenedRung<S>, RungError> {
    let lists = match providers {
        RungProviders::Gap(gap) => return Err(RungError::Gap(gap)),
        RungProviders::Lists(lists) => lists,
    };
    let mut refusals = Vec::with_capacity(lists.len());
    for list in &lists {
        let opened = base()
            .and_then(|builder| apply(builder, list).map_err(|error| (ListRefusalClass::Other, error.to_string())))
            .and_then(&commit);
        match opened {
            Ok(session) => return Ok(OpenedRung { session, placement: list.name }),
            Err((class, error)) => refusals.push(ListRefusal { list: list.name, class, error }),
        }
    }
    Err(RungError::Failed { unit, refusals })
}

#[cfg(test)]
#[path = "open_rung_tests.rs"]
mod tests;
