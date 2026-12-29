// content_on_encoded.rs: `ContentOnEncoded`, the post-encode coordination callback.

/// Post-encode coordination callback. The second parameter is the queue session
/// id that tagged the drain unit's batch claim (the encode-completion marker's
/// `session=<id>` bracket). The third is the drain unit's encode-end instant in
/// epoch milliseconds: read once from the drain clock after the unit's batch
/// commits, before the callback runs (S-521).
pub type ContentOnEncoded = Box<dyn Fn(&[String], &str, i64) + Send + Sync>;
