#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaStepOperation {
    AuditRepair,
    StorageLayoutUpgrade,
    LocusKitUpgrade,
    SchemaOpen,
    FormatStamp,
    MigrationChain,
    ManifestRefresh,
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static RECORDED: std::cell::RefCell<Option<Vec<SchemaStepOperation>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn record(op: SchemaStepOperation) {
    #[cfg(any(test, feature = "test-support"))]
    RECORDED.with(|recorded| {
        if let Some(steps) = recorded.borrow_mut().as_mut() {
            steps.push(op);
        }
    });
    let _ = op;
}

#[cfg(any(test, feature = "test-support"))]
pub(crate) fn record_schema_steps<R>(work: impl FnOnce() -> R) -> (R, Vec<SchemaStepOperation>) {
    RECORDED.with(|recorded| *recorded.borrow_mut() = Some(Vec::new()));
    let result = work();
    let steps = RECORDED.with(|recorded| recorded.borrow_mut().take()).unwrap_or_default();
    (result, steps)
}
