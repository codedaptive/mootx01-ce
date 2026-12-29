use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{V2JevJudgeSetRequest, JEV_JUDGE_STATUS_TOOL};

/// The command a user runs to turn the judge on or set its key, named in the
/// refusal of `judge: on`.
const CLI_COMMAND: &str = "mootx01 jev-judge on (with --key-stdin to set the key)";

impl V2JevJudgeSetRequest {
    /// Decode and check the arguments in order: types first
    /// (`judge`, `clear_key`; any other argument, `key` included, is unknown),
    /// then `judge: on` (CLI-only), any other switch value, and a call naming
    /// nothing.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["judge", "clear_key"])?;
        let judge = optional_string(object, "judge")?.map(str::to_owned);
        let clear_key = optional_bool(object, "clear_key")?.unwrap_or(false);
        match judge.as_deref() {
            Some("on") => {
                return Err(V2InvalidArgument::new("judge", "turning the Jev judge on is CLI-only")
                    .allowed(["off".to_owned()])
                    .correction(format!("Run {CLI_COMMAND} in a terminal; this tool can only turn the judge off or clear its key.")));
            }
            Some(other) if other != "off" => {
                return Err(V2InvalidArgument::new("judge", "judge must be off")
                    .allowed(["off".to_owned()])
                    .correction(format!("Pass off; {JEV_JUDGE_STATUS_TOOL} shows the current setting.")));
            }
            _ => {}
        }
        if judge.is_none() && !clear_key {
            return Err(V2InvalidArgument::new("arguments", "name judge off or clear_key true")
                .correction("Pass judge off, clear_key true, or both."));
        }
        Ok(Self { judge, clear_key })
    }
}
