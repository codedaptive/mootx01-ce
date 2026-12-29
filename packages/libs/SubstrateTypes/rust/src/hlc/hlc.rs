/// Hybrid Logical Clock timestamp. Ordering is lexicographic over
/// (physical_time, logical_count, node_id), giving a total order
/// within an estate.
///
/// `physical_time`: wall-clock milliseconds since Unix epoch. May
///   be skewed across replicas; receive() adopts the largest physical
///   time seen, so the clock never moves backward.
///
/// `logical_count`: monotonic counter that increments when
///   physical time does not advance. When receive() adopts a larger
///   remote physical time, the count becomes the remote count plus one.
///   At i32::MAX the next stamp carries into (physical + 1, 0); see
///   `advanced()`.
///
/// `node_id`: per-replica identifier so two replicas with
///   identical (physical, logical) still order deterministically.
///   Typically the low 32 bits of a UUID-derived hash.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HLC {
    /// Physical component: Unix epoch milliseconds.
    #[cfg_attr(feature = "serde-support", serde(rename = "physicalTime"))]
    pub physical_time: i64,
    /// Logical counter that orders events sharing one physical millisecond.
    #[cfg_attr(feature = "serde-support", serde(rename = "logicalCount"))]
    pub logical_count: i32,
    // The JSON key is "nodeID" (uppercase ID, not serde's camelCase
    // "nodeId"), so the field carries an explicit rename.
    /// Node identifier; breaks ties between identical (physical, logical) pairs.
    #[cfg_attr(feature = "serde-support", serde(rename = "nodeID"))]
    pub node_id: i32,
}
