use crate::{NoProviderGap, ProviderList};

#[derive(Clone, Debug)]
pub enum RungProviders {
    Lists(Vec<ProviderList>),
    Gap(NoProviderGap),
}
