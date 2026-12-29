// QueueKitSchema: the schema declaration type for the QueueKit jobs table.

/// Schema declaration for the QueueKit jobs table.
///
/// The table is never append-only: claim, completion and retire update rows in place.
pub struct QueueKitSchema;
