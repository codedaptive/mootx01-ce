/// The three provenance strings a fact carries alongside its
/// `source_drawer_id`: who filed it, and — for palace-imported facts —
/// which foreign key and foreign record it came from.
///
/// Callers who record no origin use `KGFactOrigin::default()`, which is
/// all-empty. Rust has no default arguments, so this `Default` takes the place of
/// the Swift defaulted parameters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct KGFactOrigin {
    /// Identity of the agent or host binary filing the fact.
    pub added_by: String,
    /// The foreign palace's stable source key for the anchoring drawer.
    pub foreign_source_key: String,
    /// The foreign palace's own id for the record that produced the fact.
    pub foreign_record_id: String,

}
