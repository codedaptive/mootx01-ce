use crate::RuntimeFailure;
use super::walk_backend_loader::WalkLoss;

impl<E> From<RuntimeFailure> for WalkLoss<E> {
    fn from(failure: RuntimeFailure) -> Self {
        WalkLoss::Asset(failure)
    }
}
