/// The concrete value returned by an owner, including migration enums that do
/// not implement Error. No thread-safety bound is needed by this synchronous CLI.
pub(crate) trait OwnerCause: std::fmt::Debug + std::any::Any {
    /// The concrete owner value, for checked downcasts. Only tests downcast:
    /// they prove the owner's value reaches the CLI boundary unchanged. The
    /// production boundary presents a cause through its Display text alone
    /// (`report_upgrade_result`), so this accessor is compiled for tests only.
    #[cfg(test)]
    fn as_any(&self) -> &dyn std::any::Any;
}

impl<T: std::fmt::Debug + std::any::Any> OwnerCause for T {
    #[cfg(test)]
    fn as_any(&self) -> &dyn std::any::Any { self }
}
