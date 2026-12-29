use crate::{ComputeUnit, NoProviderGap, ProviderList, RungProviders};

pub(crate) fn rung_providers_for(unit: ComputeUnit, lists: Vec<ProviderList>) -> RungProviders {
    if lists.is_empty() {
        return RungProviders::Gap(NoProviderGap { unit });
    }
    RungProviders::Lists(lists)
}

#[cfg(test)]
#[path = "rung_providers_for_tests.rs"]
mod tests;
