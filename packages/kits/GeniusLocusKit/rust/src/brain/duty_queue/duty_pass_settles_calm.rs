pub(super) fn duty_pass_settles_calm(jobs_run: usize, units_paid: usize, yielded: bool, gave_way: bool) -> bool {
    jobs_run > 0 && !gave_way && (units_paid > 0 || !yielded)
}
