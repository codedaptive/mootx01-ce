#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResidentBaseStep { Prefill, Decode, Extend }

impl ResidentBaseStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prefill => "prefill",
            Self::Decode => "decode",
            Self::Extend => "extend",
        }
    }
}
