use super::MootAIModelChild;

/// One package's runtime backend in the mootai child (`MootAIChild::backend`):
/// `classify` for the classifiers, selectors, GLiClass and judges, `generate`
/// for LLMLingua (a package's own backend in the child refuses the task it
/// does not serve). A cancellation stops the caller waiting and never kills
/// the shared child. Swift twin: `MootAIBackend`.
pub struct MootAIBackend {
    pub(super) package_id: String,
    pub(super) child: MootAIModelChild,
}
