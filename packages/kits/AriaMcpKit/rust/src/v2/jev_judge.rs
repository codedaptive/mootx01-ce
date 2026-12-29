//! The optional cloud fact judge (Jev) as MCP tools.
//!
//! Shaped like the recall settings tools (`recall_settings`): a status and a
//! set tool over the served estate's preferences rows `fact_judge_jev.switch`
//! and `fact_judge_jev.key` (GeniusLocusKit `estate_preference_table`).
//!
//! - `moot_jev_judge_status` takes no argument and reports the switch in force,
//!   its origin and whether a key is set: never the key. A pure read (effect
//!   `read`, the frozen read set).
//! - `moot_jev_judge_set` takes `judge` (`off` only) and `clear_key` (`true`),
//!   at least one; it writes the rows and reads the setting back. The reply is
//!   `V2SettingSetConfirmation::jev_judge`'s: the origin, and only the state
//!   the call did not set. A mutation (`tool_mutation_inventory`): a frozen
//!   serve refuses it.
//!
//! The key and turning the judge on are CLI-only:
//! `mootx01 jev-judge on` and `mootx01 jev-judge --key-stdin`. A key passed
//! through an MCP tool would sit in the AI client's transcript, and text that
//! reaches the model (a prompt injection) could otherwise turn egress on. So no
//! tool argument carries a key, and `judge: on` is refused with the command to
//! run instead; MCP can only stop egress (turn the judge off, clear the key).
//!
//! Off by default: nothing leaves the machine until a key is set and the judge
//! is on. No refusal, envelope or text carries the key. Turning the judge off or
//! clearing the key stops it at once in a running server (the judge reads the
//! key in force before each request). It is not an ARIA verb modifier: no
//! recall or capture argument carries it.

mod change_takes_effect;
mod execute_set;
mod execute_status;
mod jev_judge_tools;
mod state_json;
mod table;
mod v2_jev_judge_set_request;
mod v2_jev_judge_set_request_decode;
mod v2_jev_judge_status_request;
mod v2_jev_judge_status_request_decode;

pub(crate) use change_takes_effect::CHANGE_TAKES_EFFECT;
pub use execute_set::execute_set;
pub use execute_status::execute_status;
pub use jev_judge_tools::{JEV_JUDGE_SET_TOOL, JEV_JUDGE_STATUS_TOOL};
pub use v2_jev_judge_set_request::V2JevJudgeSetRequest;
pub use v2_jev_judge_status_request::V2JevJudgeStatusRequest;
