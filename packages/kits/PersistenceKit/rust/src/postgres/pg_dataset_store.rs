//! `PgDatasetStore`: the DatasetStore on PostgreSQL.
//! Over 150 lines: one trait impl block, which Rust keeps whole.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// DatasetStore PostgreSQL conformance — PgDatasetStore
//
// Shares `Arc<Pool>` with `PostgresStorage` (one connection per operation,
// checked out and returned on each method call). The dataset schema cache
// (`Arc<Mutex<HashMap<String, DatasetSchema>>>`) is shared so `append_rows`
// can recover the PK column for pre-sort, and `column_stats` can decode
// aggregate MIN/MAX with the correct column type.
//
// Key Postgres-specific behaviours (compared to the SQLite shim):
//
//   TEXT COLLATION: TEXT columns are declared with COLLATE "C" in CREATE TABLE
//   DDL so ORDER BY on TEXT columns uses byte order, matching SQLite's BINARY
//   default and the Rust InMemory leg's String < comparison. The COLLATE "C"
//   qualifier is emitted by `pg_dataset_type_sql` (`pg_dataset_types.rs`; not
//   by `dataset_native_type`, which is the SQLite mapping).
//
//   SYNTHETIC PRIMARY KEY: when `DatasetSchema.primary_key_column` is None, the
//   table receives `"__ds_pk" BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`.
//   This column is excluded from schema-driven SELECT projection lists (built from
//   the cached schema's `columns` field, which never includes `__ds_pk`) and from
//   INSERT column lists (Postgres assigns sequence values automatically). On a
//   schema-cache miss, `query_rows` recovers the schema from `information_schema`
//   before building the SELECT list, so `__ds_pk` remains excluded.
//
//   SCHEMA RECOVERY: on a schema-cache miss (process restart without
//   re-calling `create_dataset`), `query_rows` and `column_stats` derive
//   `DatasetSchema` from `information_schema.columns` + `key_column_usage` via
//   `recover_dataset_schema_from_pg`, populate the cache, and proceed correctly.
//   Fail closed (StorageError::BackendError) only if derivation itself fails
//   (table not found, unrecognised type string, SQL error). There is no SELECT *
//   fallback and no silent type-hint loss.
//
//   PK PRE-SORT: `append_rows` sorts rows ascending by the declared PK column
//   before INSERT in the dataset sort order `dataset_sort_cmp` (PERSISTENCEKIT_SPEC
//   I-26; the same function as the SQLite shim and the InMemory store). The PK
//   column name comes from the cached schema.
//
//   COLUMN STATS DECODING: `column_stats` calls `read_value(row, idx, Some(col_type), ..)`
//   with the column's declared `ColumnType` so DOUBLE PRECISION MIN/MAX decodes
//   as `TypedValue::Float(f64)` — satisfying the f64 wire rule. On a cache miss
//   the type is recovered from information_schema before the aggregate query.
// ─────────────────────────────────────────────────────────────────────

/// PostgreSQL implementation of `DatasetStore`.
///
/// Shares `Arc<Pool>` with `PostgresStorage` so every operation
/// checks out a connection, executes, and returns it — the same pattern
/// as `PgRowStore` and `PgBlobStore`. The dataset schema cache is shared via
/// `Arc<Mutex<HashMap<String, DatasetSchema>>>` so `append_rows` and
/// `column_stats` can reference the schema without a separate introspection
/// round-trip to PostgreSQL.
pub struct PgDatasetStore {
    pub(super) pool: Arc<Pool>,
    /// Dataset schema cache — keyed by `dataset_table_name(id)`.
    /// Populated by `create_dataset`; consumed by `append_rows` and
    /// `column_stats`.
    pub(super) schemas: Arc<Mutex<HashMap<String, DatasetSchema>>>,
    pub(super) observers: Arc<ObserverRegistry>,
    pub(super) cache: Option<Arc<CachingRowStore>>,
}

impl DatasetStore for PgDatasetStore {

    // MARK: create_dataset

    fn create_dataset(
        &self,
        id: uuid::Uuid,
        schema: &DatasetSchema,
        indexes: &[DatasetIndexDeclaration],
    ) -> StorageResult<()> {
        // Validate all user-supplied column names BEFORE acquiring a connection.
        for col in &schema.columns {
            validate_sql_identifier(&col.name)?;
        }
        for idx in indexes {
            validate_sql_identifier(&idx.column)?;
        }

        let table_name = dataset_table_name(id);
        let mut conn = self.pool.checkout()?;
        let client = conn.get_mut();

        // Build CREATE TABLE DDL.
        //
        // Shape — no declared PK (`schema.primary_key_column == None`):
        //   CREATE TABLE IF NOT EXISTS "ds_<hex>" (
        //     "__ds_pk" BIGINT GENERATED ALWAYS AS IDENTITY,
        //     "col1" TEXT COLLATE "C" NOT NULL,
        //     "col2" DOUBLE PRECISION,
        //     PRIMARY KEY ("__ds_pk")
        //   )
        //
        // Shape — declared PK "rank":
        //   CREATE TABLE IF NOT EXISTS "ds_<hex>" (
        //     "rank" BIGINT NOT NULL,
        //     "name" TEXT COLLATE "C",
        //     PRIMARY KEY ("rank")
        //   )
        let mut parts: Vec<String> = Vec::new();
        let has_declared_pk = schema.primary_key_column.is_some();

        if !has_declared_pk {
            // Hidden identity column carries the PK when no user-declared PK
            // exists. Excluded from schema-driven SELECT and INSERT column lists:
            // the cached schema's `columns` field never includes `__ds_pk`, so
            // `query_rows` and `append_rows` do not reference it — Postgres assigns
            // sequence values automatically. `recover_dataset_schema_from_pg`
            // also excludes it via the `column_name != '__ds_pk'` filter.
            parts.push(r#""__ds_pk" BIGINT GENERATED ALWAYS AS IDENTITY"#.to_string());
        }

        for col in &schema.columns {
            let type_sql = pg_dataset_type_sql(col.column_type);
            let nullable = if col.nullable { "" } else { " NOT NULL" };
            parts.push(format!("{} {}{}", quote_identifier(&col.name), type_sql, nullable));
        }

        if let Some(pk) = &schema.primary_key_column {
            parts.push(format!("PRIMARY KEY ({})", quote_identifier(pk)));
        } else {
            parts.push(r#"PRIMARY KEY ("__ds_pk")"#.to_string());
        }

        let create_sql = format!(
            "CREATE TABLE IF NOT EXISTS {} (\n  {}\n)",
            quote_identifier(&table_name),
            parts.join(",\n  ")
        );
        client.batch_execute(&create_sql).map_err(|e| StorageError::BackendError {
            underlying: format!("create_dataset DDL: {}", pg_err_text(&e)),
        })?;

        // Secondary indexes. Names are generated (`dsi_<hex>_<col>`), and the
        // table and index names go through `quote_identifier` like every
        // other identifier embedded in SQL.
        for idx in indexes {
            let unique = if idx.unique { "UNIQUE " } else { "" };
            let idx_name = dataset_index_name(id, &idx.column);
            let idx_sql = format!(
                "CREATE {unique}INDEX IF NOT EXISTS {} \
                 ON {} ({})",
                quote_identifier(&idx_name),
                quote_identifier(&table_name),
                quote_identifier(&idx.column)
            );
            client.batch_execute(&idx_sql).map_err(|e| StorageError::BackendError {
                underlying: format!("create_dataset index DDL: {}", pg_err_text(&e)),
            })?;
        }

        // Cache schema for subsequent operations.
        self.schemas.lock().unwrap().insert(table_name, schema.clone());
        Ok(())
    }

    // MARK: append_rows

    fn append_rows(
        &self,
        id: uuid::Uuid,
        rows: &[BTreeMap<String, TypedValue>],
    ) -> StorageResult<()> {
        if rows.is_empty() {
            return Ok(());
        }

        let table_name = dataset_table_name(id);

        // Validate column names from the first row.
        if let Some(first) = rows.first() {
            for key in first.keys() {
                validate_sql_identifier(key)?;
            }
        }

        // Recover PK column from the cached schema for pre-sort.
        let pk_column: Option<String> = {
            let guard = self.schemas.lock().unwrap();
            guard.get(&table_name).and_then(|s| s.primary_key_column.clone())
        };

        // Pre-sort ascending by declared PK column before INSERT so rowid
        // assignment tracks key order. No pre-sort when PK is None (identity
        // column gets insertion-order assignment).
        let mut sorted_rows: Vec<BTreeMap<String, TypedValue>> = rows.to_vec();
        if let Some(ref pk) = pk_column {
            sorted_rows.sort_by(|a, b| {
                dataset_sort_cmp(
                    a.get(pk).unwrap_or(&TypedValue::Null),
                    b.get(pk).unwrap_or(&TypedValue::Null),
                )
            });
        }

        // Check out one connection for the entire transaction — GLK_BATCH1 pattern.
        // BEGIN / INSERT all rows / COMMIT. ROLLBACK + discard connection on error.
        // The observer invalidator is asynchronous; also evict before returning.
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        let mut conn = self.pool.checkout()?;

        let result: StorageResult<()> = (|| {
            conn.get_mut().batch_execute("BEGIN").map_err(|e| StorageError::BackendError {
                underlying: format!("append_rows BEGIN: {}", pg_err_text(&e)),
            })?;
            for row in &sorted_rows {
                pg_dataset_insert_row(conn.get_mut(), &table_name, row)?;
            }
            conn.get_mut().batch_execute("COMMIT").map_err(|e| StorageError::BackendError {
                underlying: format!("append_rows COMMIT: {}", pg_err_text(&e)),
            })?;
            Ok(())
        })();

        if let Err(ref _e) = result {
            // Best-effort ROLLBACK. If ROLLBACK fails, discard the connection
            // so a broken transaction is never recycled back to the pool.
            if conn.get_mut().batch_execute("ROLLBACK").is_err() {
                conn.discard();
                return result;
            }
        } else {
            for row in sorted_rows.into_iter().filter(|row| !row.is_empty()) {
                let key = crate::row_key_derivation::dataset_row_key(&row);
                self.observers.emit(&TableChange {
                    table: table_name.clone(),
                    event: StorageEvent::Insert,
                    row_key: Some(key),
                    values: Some(row),
                    hlc: None,
                    origin: ChangeOrigin::Local,
                    changed_columns: None,
                });
            }
        }
        result
    }

    // MARK: query_rows

    fn query_rows(
        &self,
        id: uuid::Uuid,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        columns: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>> {
        let table_name = dataset_table_name(id);

        // Identifier syntax comes first (S-190, contract C2): the table name and
        // every requested column must be safe identifiers before the schema is
        // looked up or recovered, so a malformed name is `InvalidIdentifier`
        // whether or not the dataset exists. `declared` of `None` skips the
        // declaration check, which runs below once the schema is resolved.
        if let Some(requested) = columns {
            crate::error::validate_projected_columns(&table_name, requested, None)?;
        }

        // Schema resolution: check cache first (brief lock), recover on miss.
        //
        // On a cache hit, `__ds_pk` is excluded from the SELECT list because the
        // cached schema's `columns` field holds only user-declared columns. On a
        // cache miss (process restart without re-calling create_dataset), we derive
        // the schema from information_schema via `recover_dataset_schema_from_pg`,
        // populate the cache, and proceed identically to the cache-hit path.
        // Fail closed (BackendError) only if derivation itself fails — table absent,
        // unrecognised type string, or SQL error.
        let schema: DatasetSchema = {
            let maybe_cached = {
                let guard = self.schemas.lock().unwrap();
                guard.get(&table_name).cloned()
            };
            match maybe_cached {
                Some(s) => s,
                None => {
                    let recovered = recover_dataset_schema_from_pg(&self.pool, &table_name)?;
                    self.schemas.lock().unwrap().insert(table_name.clone(), recovered.clone());
                    recovered
                }
            }
        };

        // Build the projected column list. When `columns` is Some and non-empty,
        // every name is checked (S-190): it must be a safe identifier and a
        // column of the dataset schema (the cached or recovered `columns`, which
        // never include `__ds_pk`). The identifiers are checked before schema
        // discovery (which may recover the schema from information_schema), and
        // the declaration is checked before the row SELECT is built. A name the
        // schema does not hold is refused, never dropped. The checked names are
        // then selected in schema order; an empty or absent list projects all
        // columns.
        let projected: Vec<ColumnDeclaration> = match columns {
            Some(requested) if !requested.is_empty() => {
                let declared: std::collections::HashSet<String> =
                    schema.columns.iter().map(|c| c.name.clone()).collect();
                crate::error::validate_projected_columns(&table_name, requested, Some(&declared))?;
                let requested_set: std::collections::HashSet<&str> =
                    requested.iter().map(|s| s.as_str()).collect();
                schema.columns.iter()
                    .filter(|c| requested_set.contains(c.name.as_str()))
                    .cloned()
                    .collect()
            }
            _ => schema.columns.clone(),
        };
        crate::error::validate_text_predicate_columns(&table_name, predicate, |c| {
            schema.columns.iter().find(|d| d.name == c).map(|d| d.column_type)
        })?;

        let col_select = projected
            .iter()
            .map(|c| format!("\"{}\"", c.name))
            .collect::<Vec<_>>()
            .join(", ");

        let mut sql = format!("SELECT {col_select} FROM {}", quote_identifier(&table_name));
        let mut binds: Vec<TypedValue> = Vec::new();

        if let Some(pred) = predicate {
            let where_sql = compile_predicate(pred, &mut binds, &|_| false)?;
            sql.push_str(" WHERE ");
            sql.push_str(&where_sql);
        }

        if !order_by.is_empty() {
            let parts: Vec<String> = order_by
                .iter()
                .map(|clause| -> StorageResult<String> {
                    validate_sql_identifier(&clause.column.name)?;
                    let dir = if clause.direction == OrderDirection::Ascending {
                        "ASC"
                    } else {
                        "DESC"
                    };
                    // No explicit COLLATE needed: TEXT columns carry COLLATE "C"
                    // in their column definition, so ORDER BY inherits it.
                    Ok(format!("\"{}\" {}", clause.column.name, dir))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(" ORDER BY ");
            sql.push_str(&parts.join(", "));
        }

        if let Some(lim) = limit {
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(off) = offset {
            sql.push_str(&format!(" OFFSET {off}"));
        }

        let params: Vec<PgParam> = binds.iter().map(to_param).collect();

        let mut conn = self.pool.checkout()?;
        let pg_rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| StorageError::BackendError {
                underlying: format!("query_rows: {}", pg_err_text(&e)),
            })?;

        let result: Vec<StorageRow> = pg_rows
            .iter()
            .map(|row| {
                let mut map: BTreeMap<String, TypedValue> = BTreeMap::new();
                for (idx, col) in projected.iter().enumerate() {
                    // Use the declared ColumnType as the type hint so DOUBLE
                    // PRECISION decodes as TypedValue::Float(f64) (f64 wire rule).
                    // The type hint is always present — schema is always resolved
                    // (either from cache or recovered via information_schema).
                    // A value that does not decode fails the read.
                    let val = read_value(row, idx, Some(col.column_type), &table_name, &col.name)?;
                    map.insert(col.name.clone(), val);
                }
                Ok(StorageRow::new(map))
            })
            .collect::<StorageResult<Vec<StorageRow>>>()?;

        Ok(result)
    }

    // MARK: column_stats

    fn column_stats(&self, id: uuid::Uuid, column: &str) -> StorageResult<DatasetColumnStats> {
        // Validate user-supplied column name before it enters any SQL.
        validate_sql_identifier(column)?;

        let table_name = dataset_table_name(id);

        // Schema resolution: look up the column type from the cache, recover
        // on miss. The declared ColumnType is required to decode MIN/MAX correctly —
        // DOUBLE PRECISION must yield TypedValue::Float(f64), not Null (f64 wire rule).
        // On a cache miss we derive the full schema from information_schema, populate
        // the cache, and extract the column type. Fail closed if the column is absent
        // from the recovered schema (schema mismatch — should never occur in practice
        // since the table exists, but signals a data integrity issue if it does).
        let col_type: ColumnType = {
            let maybe = {
                let guard = self.schemas.lock().unwrap();
                guard.get(&table_name)
                    .and_then(|s| s.columns.iter().find(|c| c.name == column))
                    .map(|c| c.column_type)
            };
            match maybe {
                Some(ct) => ct,
                None => {
                    let recovered = recover_dataset_schema_from_pg(&self.pool, &table_name)?;
                    let ct = recovered.columns.iter()
                        .find(|c| c.name == column)
                        .map(|c| c.column_type)
                        .ok_or_else(|| StorageError::BackendError {
                            underlying: format!(
                                "column_stats: column {:?} not found in recovered schema for {:?}",
                                column, table_name
                            ),
                        })?;
                    self.schemas.lock().unwrap().insert(table_name.clone(), recovered);
                    ct
                }
            }
        };

        // Single aggregate query — five values in one round trip.
        let sql = format!(
            r#"SELECT COUNT("{col}") AS cnt, COUNT(DISTINCT "{col}") AS dcnt,
                      COUNT(*) - COUNT("{col}") AS ncnt,
                      MIN("{col}") AS min_val, MAX("{col}") AS max_val
               FROM {table}"#,
            col = column,
            table = quote_identifier(&table_name)
        );

        let mut conn = self.pool.checkout()?;
        let rows = conn
            .get_mut()
            .query(&sql, &[])
            .map_err(|e| StorageError::BackendError {
                underlying: format!("column_stats query: {}", pg_err_text(&e)),
            })?;

        match rows.first() {
            None => Ok(DatasetColumnStats {
                count: 0,
                distinct_count: 0,
                null_count: 0,
                min: TypedValue::Null,
                max: TypedValue::Null,
            }),
            Some(row) => {
                // The three counts are the SELECT's first three cells. A count
                // that does not read raises; it never reads as 0.
                let count: i64 = read_cell(row, 0, &table_name, "cnt")?;
                let distinct_count: i64 = read_cell(row, 1, &table_name, "dcnt")?;
                let null_count: i64 = read_cell(row, 2, &table_name, "ncnt")?;
                // MIN/MAX: pass the recovered ColumnType as the type hint so
                // DOUBLE PRECISION decodes as TypedValue::Float(f64) — satisfying
                // the cross-leg f64 wire rule. TypedValue::Null when no non-null rows.
                // The type is always available (cache hit or recovery above).
                let min = read_value(row, 3, Some(col_type), &table_name, column)?;
                let max = read_value(row, 4, Some(col_type), &table_name, column)?;
                Ok(DatasetColumnStats {
                    count,
                    distinct_count,
                    null_count,
                    min,
                    max,
                })
            }
        }
    }

    // MARK: drop_dataset

    fn drop_dataset(&self, id: uuid::Uuid) -> StorageResult<()> {
        let table_name = dataset_table_name(id);
        let mut conn = self.pool.checkout()?;
        conn.get_mut()
            .batch_execute(&format!("DROP TABLE IF EXISTS {}", quote_identifier(&table_name)))
            .map_err(|e| StorageError::BackendError {
                underlying: format!("drop_dataset: {}", pg_err_text(&e)),
            })?;
        // Remove from schema cache so a subsequent create_dataset starts clean.
        self.schemas.lock().unwrap().remove(&table_name);
        Ok(())
    }
}
