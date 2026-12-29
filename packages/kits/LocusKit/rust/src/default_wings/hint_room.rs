/// Room name for per-wing hint memories seeded at provision.
/// A drawer filed in this room IS the hint memory for the wing.
/// Under the node-tree model, wings are node rows in the `nodes` table and drawers
/// reference their parent room via `parent_node_id`.
/// The hint memory is a NORMAL drawer: embedded, recallable, user-deletable.
pub const HINT_ROOM: &str = "AI_Charter_Hint";
