//! `EstateCoordinator::set_model_directory_resolver`: Install the model-directory resolver used by
//! every later activation.

use super::*;

impl EstateCoordinator {
    /// Install the model-directory resolver used by every later activation,
    /// then retry activation, without seeding, on every open estate whose
    /// span lane is off for want of an encoder and not dead.
    pub fn set_model_directory_resolver(&mut self, resolver: Box<dyn ModelDirectoryResolving>) {
        self.model_directory_resolver = resolver;
        self.retry_lane_off_activation();
    }
}
