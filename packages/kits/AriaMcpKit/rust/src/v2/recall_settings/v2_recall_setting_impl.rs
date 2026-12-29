//! Each recall setting's tool names, argument key and allowed values.
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::CandidatePick;

use super::{
    V2RecallSetting, RECALL_CANDIDATE_PICK_SET_TOOL, RECALL_CANDIDATE_PICK_STATUS_TOOL, RECALL_EFFORT_SET_TOOL,
    RECALL_EFFORT_STATUS_TOOL,
};

impl V2RecallSetting {
    /// The name of the tool that reports this setting.
    pub fn status_tool_name(self) -> &'static str {
        match self {
            Self::Effort => RECALL_EFFORT_STATUS_TOOL,
            Self::CandidatePick => RECALL_CANDIDATE_PICK_STATUS_TOOL,
        }
    }

    /// The name of the tool that changes this setting.
    pub fn set_tool_name(self) -> &'static str {
        match self {
            Self::Effort => RECALL_EFFORT_SET_TOOL,
            Self::CandidatePick => RECALL_CANDIDATE_PICK_SET_TOOL,
        }
    }

    /// The set tool's one argument and the data key.
    pub fn key(self) -> &'static str {
        match self {
            Self::Effort => "effort",
            Self::CandidatePick => "candidate_pick",
        }
    }

    pub(super) fn allowed(self) -> Vec<String> {
        match self {
            Self::Effort => CrossEncoderEffort::ALL.iter().map(|l| l.as_str().to_string()).collect(),
            Self::CandidatePick => CandidatePick::ALL.iter().map(|p| p.as_str().to_string()).collect(),
        }
    }
}
