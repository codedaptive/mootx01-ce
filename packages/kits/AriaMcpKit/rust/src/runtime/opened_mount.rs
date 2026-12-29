use crate::estate_host::EstateHostConfig;
use crate::estate_registry::OpenEstate;

pub(super) struct OpenedMount {
    pub(super) estate: OpenEstate,
    pub(super) host_config: EstateHostConfig,
}
