use super::{SpanEncodeBatchResult, SpanEncodeFailureKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SpanEncodeFailing {
    count: usize,
    kind: SpanEncodeFailureKind,
}

impl SpanEncodeFailing {
    pub(crate) fn from_batch(result: &SpanEncodeBatchResult) -> Option<Self> {
        if result.encoded != 0 || result.failed == 0 {
            return None;
        }
        result.first_failure.map(|kind| SpanEncodeFailing { count: result.failed, kind })
    }

    pub(crate) fn detail_suffix(&self) -> String {
        format!("; encode failing: {} ({})", self.count, self.kind.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(encoded: usize, failed: usize, first_failure: Option<SpanEncodeFailureKind>) -> SpanEncodeBatchResult {
        SpanEncodeBatchResult { encoded, failed, first_failure, ..SpanEncodeBatchResult::default() }
    }

    #[test]
    fn from_batch_reports_only_a_wholly_failing_batch() {
        let rows = [
            ("encoded drawers", batch(1, 3, Some(SpanEncodeFailureKind::InferenceFailed)), None),
            ("no failures", batch(0, 0, None), None),
            ("store-side failures only", batch(0, 2, None), None),
            ("wholly failing", batch(0, 3, Some(SpanEncodeFailureKind::InferenceFailed)), Some("; encode failing: 3 (inference failed)")),
        ];
        for (name, result, suffix) in rows {
            let failing = SpanEncodeFailing::from_batch(&result);
            assert_eq!(failing.map(|f| f.detail_suffix()).as_deref(), suffix, "{name}");
        }
    }
}
