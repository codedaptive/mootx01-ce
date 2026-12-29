use super::DutyKind;

pub(super) fn duty_pass_requeues(kind: DutyKind, jobs_run: usize, advanced: bool, remaining: usize, yielded: bool, gave_way: bool) -> bool {
    jobs_run > 0 && kind != DutyKind::RetrainBasis && ((gave_way && (kind == DutyKind::SpanEncode || advanced)) || (!yielded && advanced && remaining > 0))
}
