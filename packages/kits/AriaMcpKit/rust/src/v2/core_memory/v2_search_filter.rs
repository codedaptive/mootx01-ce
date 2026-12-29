/// Validated filter values for `moot_memory_search`. Unknown spellings are
/// rejected at decode with `V2InvalidArgument`, producing a -32602 INVALID_PARAMS
/// error rather than a success-shaped refusal envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2SearchFilter { Unconfirmed, UserConfirmed, Exportable, Contained, Pinned }
