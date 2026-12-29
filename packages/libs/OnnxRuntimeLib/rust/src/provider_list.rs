use crate::ProviderEntry;

#[derive(Clone, Debug)]
pub struct ProviderList {
    pub name: &'static str,
    pub entry: ProviderEntry,
}
