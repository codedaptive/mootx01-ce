use super::support::q;

/// Raw-connection metrics probe (separate read connection; the estate's own
/// connection stays inside the coordinator's storage).
pub(super) fn probe(path: &str, label: &str) {
    let conn = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("probe open");
    let one = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap_or(-1) };
    q(&format!("{label}.page_count"), one("PRAGMA page_count"));
    q(
        &format!("{label}.freelist_count"),
        one("PRAGMA freelist_count"),
    );
    q(&format!("{label}.page_size"), one("PRAGMA page_size"));
    for table in [
        "chunks",
        "corpus_metadata",
        "vectors",
        "iix_termfreqs",
        "iix_doclens",
        "drawers",
        "corpus_documents",
        "corpus_index_state",
    ] {
        let count = conn
            .query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap_or(-1);
        q(&format!("{label}.rows.{table}"), count);
    }
    // Per-table bytes via dbstat (aggregated). The vendored SQLCipher build defines
    // neither SQLITE_ENABLE_DBSTAT_VTAB nor SQLITE_ENABLE_STAT4 (the .define list in
    // packages/libs/SQLCipher/rust/build.rs), so on the linked engine dbstat does not
    // exist and prepare fails with "no such table: dbstat". The probe emits an explicit
    // `unavailable` line rather than dropping the metric, so the evidence records that
    // per-table bytes are missing and why. The census below still runs.
    match conn.prepare(
        "SELECT name, sum(pgsize) FROM dbstat GROUP BY name ORDER BY sum(pgsize) DESC LIMIT 12",
    ) {
        Ok(mut stmt) => {
            match stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
                Ok(rows) => {
                    for row in rows {
                        match row {
                            Ok((name, bytes)) => q(&format!("{label}.bytes.{name}"), bytes),
                            Err(err) => {
                                q(&format!("{label}.bytes"), format!("unavailable: {err}"));
                            }
                        }
                    }
                }
                Err(err) => {
                    q(&format!("{label}.bytes"), format!("unavailable: {err}"));
                }
            }
        }
        Err(err) => {
            q(
                &format!("{label}.bytes"),
                format!("unavailable: dbstat vtab not in the linked engine ({err})"),
            );
        }
    }
    // Per-provider/lane row census — the five-signal qualification's
    // headline shape.
    if let Ok(mut stmt) = conn
        .prepare("SELECT model_id, vector_index, count(*) FROM vectors GROUP BY 1, 2 ORDER BY 1, 2")
    {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        }) {
            for row in rows.flatten() {
                q(&format!("{label}.vectors.{}.lane{}", row.0, row.1), row.2);
            }
        }
    }
    if let Ok(mut stmt) = conn
        .prepare("SELECT model_id, count(*) FROM corpus_provider_coverage GROUP BY 1 ORDER BY 1")
    {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        {
            for row in rows.flatten() {
                q(&format!("{label}.coverage.{}", row.0), row.1);
            }
        }
    }
    let file = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let wal = std::fs::metadata(format!("{path}-wal"))
        .map(|m| m.len())
        .unwrap_or(0);
    let shm = std::fs::metadata(format!("{path}-shm"))
        .map(|m| m.len())
        .unwrap_or(0);
    // Sidecar + queue siblings share the db file's directory.
    let stem = path.trim_end_matches(".sqlite");
    let vec_sidecar = std::fs::metadata(format!("{stem}.vectors.vec"))
        .map(|m| m.len())
        .unwrap_or(0);
    let mut dir_total = 0u64;
    if let Some(parent) = std::path::Path::new(path).parent() {
        if let Ok(entries) = std::fs::read_dir(parent) {
            let mut queue_bytes = 0u64;
            for entry in entries.flatten() {
                if let Ok(meta) = entry.metadata() {
                    if meta.is_file() {
                        dir_total += meta.len();
                        let name = entry.file_name().to_string_lossy().to_string();
                        if name.contains("queue") {
                            queue_bytes += meta.len();
                        }
                    }
                }
            }
            q(&format!("{label}.queue_bytes"), queue_bytes);
        }
    }
    q(&format!("{label}.file_bytes"), file);
    q(&format!("{label}.wal_bytes"), wal);
    q(&format!("{label}.shm_bytes"), shm);
    q(&format!("{label}.vec_sidecar_bytes"), vec_sidecar);
    q(&format!("{label}.estate_dir_bytes"), dir_total);
}
