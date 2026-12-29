//! Connected recall reports each match's room as the room DISPLAY NAME of the
//! drawer's parent node (`ConnectedMatch.room`), on the anchor lane and on the
//! walk lane alike.
//!
//! WHY: the ARIA surface shows `room` to the caller, and a node id is not a
//! name. The recipe must resolve names through
//! `EstateCoordinator::try_resolve_drawer_node_names`, so a caller sees a room
//! name, not a node id. A parent node id that the node store does not hold has no name
//! to report, so the room is `""`, never the raw id.
//!
//! These tests pin that contract: `run_connected_recall` resolves the parent
//! node ids of the emitted rows in one `try_resolve_drawer_node_names` call (step 6,
//! ROOM NAMES, in `src/connected_recall/run_connected_recall.rs`) and sets `room` to
//! the display name on both lanes, or `""` when the id is unknown.
//!
//! Estate setup follows `src/precise_recall/support.rs` (`coord_with_rows`): an
//! `InMemoryDrawerStore` behind `EstateCoordinator::open`, with drawers filed
//! through `coord.capture`. No corpus or vector store is registered, so the
//! anchor lane is the coordinator's coarse grab: the newest `max(limit, 20)`
//! drawers by event time, whatever the query says. That window decides which
//! drawers are anchors, so the walk-only fixtures place the walk target outside
//! it (see `FILLERS`). Walk-only rows are reached by a tunnel written straight
//! to the store, as `composed_recall/support/seed.rs` writes its fixture tunnels. Both tunnel
//! endpoints carry wing "w", so the wing-scoped tunnel read
//! (`recall_tunnels("w")`) returns the edge.

mod support;

mod room_display_name;
