use crate::estate_registry::EstateRegistry;

pub struct EstateV2MemoryService<'a> {
    pub(super) registry: &'a EstateRegistry,
    pub(super) posture: crate::estate_posture::EstatePosture,
}
