use super::v2_answer_mode::V2AnswerMode;

impl V2AnswerMode {
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Never  => "never",
            Self::Always => "always",
            Self::Auto   => "auto",
        }
    }
}
