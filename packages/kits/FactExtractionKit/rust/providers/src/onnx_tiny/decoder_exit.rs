#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecoderExit {
    StopToken(u32),
    CacheCapacity,
    MaximumNewTokens,
}

impl DecoderExit {
    pub(super) fn refusal(&self, generated: usize, scalars: usize) -> String {
        let exit = match self {
            Self::StopToken(id) => format!("stop token {id}"),
            Self::CacheCapacity => "cache capacity".into(),
            Self::MaximumNewTokens => "maximum new tokens".into(),
        };
        format!("output ended without a complete JSON object: exit {exit}, {generated} tokens generated, {scalars} scalars decoded")
    }
}
