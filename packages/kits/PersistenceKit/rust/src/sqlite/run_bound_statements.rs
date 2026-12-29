use super::*;

impl SqliteStorage {
    pub(crate) fn run_bound_statements(&self, statements: &[BoundStatement]) -> StorageResult<Vec<StatementOutcome>> {
        let mut outcomes = Vec::with_capacity(statements.len());
        self.transaction(IsolationLevel::Serializable, &mut |_: &dyn StorageTransaction| {
            for statement in statements {
                let mut inner = self.inner.lock().map_err(|_| StorageError::BackendError {
                    underlying: "transact: the connection lock is poisoned".into(),
                })?;
                outcomes.push(inner.run_write(|inner| run_bound_statement(&inner.conn, statement))?);
            }
            Ok(())
        })?;
        Ok(outcomes)
    }
}

fn run_bound_statement(conn: &Connection, statement: &BoundStatement) -> StorageResult<StatementOutcome> {
    let sql_err = |e: rusqlite::Error| map_sql_err(e, "transact");
    let mut prepared = conn.prepare(&statement.sql).map_err(sql_err)?;
    let params = params_from_iter(statement.params.iter());
    if prepared.column_count() == 0 {
        return prepared.execute(params).map(|changes| StatementOutcome::Changes(changes as u64)).map_err(sql_err);
    }
    let names: Vec<String> = prepared.column_names().into_iter().map(str::to_owned).collect();
    refuse_duplicate_name(&names)?;
    let mut rows = prepared.query(params).map_err(sql_err)?;
    let mut collected = Vec::new();
    while let Some(row) = rows.next().map_err(sql_err)? {
        let cells = names
            .iter()
            .enumerate()
            .map(|(index, name)| Ok((name.clone(), finite_cell(name, row.get::<_, SqlValue>(index).map_err(sql_err)?)?)))
            .collect::<StorageResult<Vec<_>>>()?;
        collected.push(cells);
    }
    Ok(StatementOutcome::Rows(collected))
}

fn refuse_duplicate_name(names: &[String]) -> StorageResult<()> {
    match names.iter().enumerate().find(|(index, name)| names[..*index].contains(name)) {
        Some((_, name)) => Err(StorageError::InvalidQuery {
            detail: format!("transact: result column \"{name}\" appears more than once"),
        }),
        None => Ok(()),
    }
}

fn finite_cell(name: &str, value: SqlValue) -> StorageResult<SqlValue> {
    match value {
        SqlValue::Real(real) if !real.is_finite() => Err(StorageError::InvalidQuery {
            detail: format!("transact: result column \"{name}\" holds a non-finite REAL"),
        }),
        other => Ok(other),
    }
}
