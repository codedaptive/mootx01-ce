#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static RECORDED: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(any(test, feature = "test-support"))]
pub(super) fn note_statement(sql: &str) {
    RECORDED.with_borrow_mut(|recorded| {
        if let Some(statements) = recorded {
            statements.push(sql.to_owned());
        }
    });
}

#[cfg(not(any(test, feature = "test-support")))]
pub(super) fn note_statement(_sql: &str) {}

#[cfg(any(test, feature = "test-support"))]
pub fn record_postgres_statements<T>(body: impl FnOnce() -> T) -> (T, Vec<String>) {
    let outer = RECORDED.with_borrow_mut(|recorded| recorded.replace(Vec::new()));
    let value = body();
    let statements = RECORDED.with_borrow_mut(|recorded| std::mem::replace(recorded, outer));
    (value, statements.unwrap_or_default())
}
