use super::{IngressHook, PreDecodeHook, V2ChainRegistration, V2EgressHook};

impl V2ChainRegistration {
    /// Construct a registration with optional transform, ingress and egress
    /// contributions.
    pub fn new(concern_name: impl Into<String>) -> Self {
        Self {
            concern_name: concern_name.into(),
            transform: None,
            ingress: None,
            egress: None,
        }
    }

    /// Set the pre-decode transform hook.
    pub fn with_transform(mut self, position: i32, hook: PreDecodeHook) -> Self {
        self.transform = Some((position, hook));
        self
    }

    /// Set the ingress hook.
    pub fn with_ingress(mut self, position: i32, hook: IngressHook) -> Self {
        self.ingress = Some((position, hook));
        self
    }

    /// Clone just the transform component into a new registration.
    ///
    /// Used by the test seam on `Dispatcher` to consume pre-decode registrations
    /// without requiring `&mut self` on `handle`.  Ingress and egress hooks are
    /// `Box<dyn Fn>` and cannot be cloned; the transform hook is `Arc<dyn Fn>` and
    /// can be.  Only the transform field is carried over.
    pub(crate) fn clone_transform_only(&self) -> Self {
        Self {
            concern_name: self.concern_name.clone(),
            transform: self.transform.as_ref().map(|(pos, hook)| (*pos, std::sync::Arc::clone(hook))),
            ingress: None,
            egress: None,
        }
    }

    /// Set the egress hook.
    pub fn with_egress(mut self, position: i32, hook: V2EgressHook) -> Self {
        self.egress = Some((position, hook));
        self
    }
}
