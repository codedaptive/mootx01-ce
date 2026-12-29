use super::*;
use rusqlite::trace::{TraceEvent, TraceEventCodes};

impl SqliteStorage {
    pub fn record_statements<T>(&self, body: impl FnOnce() -> T) -> StorageResult<(T, Vec<String>)> {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&recorded);
        self.trace_statements(TraceEventCodes::SQLITE_TRACE_STMT, Some(move |event: TraceEvent<'_>| {
            if let TraceEvent::Stmt(_, sql) = event {
                sink.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(sql.to_owned());
            }
        }))?;
        let value = body();
        self.trace_statements(TraceEventCodes::empty(), None::<fn(TraceEvent<'_>)>)?;
        let statements = std::mem::take(&mut *recorded.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        Ok((value, statements))
    }

    fn trace_statements<F: FnMut(TraceEvent<'_>) + Send + 'static>(
        &self,
        mask: TraceEventCodes,
        trace: Option<F>,
    ) -> StorageResult<()> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .conn
            .trace_v2(mask, trace)
            .map_err(|e| map_sql_err(e, "<trace>"))
    }
}
