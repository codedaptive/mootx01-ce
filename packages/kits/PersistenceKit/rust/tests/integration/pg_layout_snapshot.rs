use super::storage_layout_ledger_support::pg_client;

pub(super) fn pg_snapshot(url: &str) -> Vec<(String, String)> {
    let mut client = pg_client(url);
    let mut snapshot = Vec::new();
    for (catalog, key, scope) in [
        ("pg_class", "oid", "relnamespace"),
        ("pg_attribute", "attrelid, attnum", "attrelid"),
        ("pg_index", "indexrelid", "indrelid"),
        ("pg_proc", "oid", "pronamespace"),
        ("pg_trigger", "oid", "tgrelid"),
    ] {
        let namespace = "'moot'::regnamespace";
        let filter = if scope.ends_with("namespace") {
            format!("{scope} = {namespace}")
        } else {
            format!("{scope} IN (SELECT oid FROM pg_class WHERE relnamespace = {namespace})")
        };
        let query = format!("SELECT ROW('{catalog}', {key})::text, xmin::text FROM pg_catalog.{catalog} WHERE {filter} ORDER BY 1");
        for row in client.query(&query, &[]).unwrap() {
            snapshot.push((row.get(0), row.get(1)));
        }
    }
    for table in client.query("SELECT quote_ident(relname) FROM pg_class WHERE relnamespace='moot'::regnamespace AND relkind IN ('r','p','f') ORDER BY 1", &[]).unwrap() {
        let name: String = table.get(0);
        let query = format!("SELECT ROW(t.tableoid, t.*)::text, t.xmin::text FROM moot.{name} t ORDER BY 1, 2");
        for row in client.query(&query, &[]).unwrap() {
            snapshot.push((row.get(0), row.get(1)));
        }
    }
    snapshot
}
