// Exit 2 is botLink-surface semantics (tool ran, isError true). It is
// deliberately NOT added to the spec-section-5 exit module: exit 2 only
// applies to the botlink surface, and adding it there would imply it is
// meaningful across all subcommands.
pub(super) const TOOL_ERROR: u8 = 2;
