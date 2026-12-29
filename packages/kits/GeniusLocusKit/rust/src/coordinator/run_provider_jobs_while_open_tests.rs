use super::*;
use std::cell::Cell;

#[test]
fn run_provider_jobs_while_open_rows() {
    for (case, close_after, expected, calls) in [
        ("open throughout", None, Ok(3), 4),
        ("closes after first job", Some(1), Err(ProviderTrainingStop::NotOpen), 1),
        ("closed before the first job gives estateNotOpen with zero calls", Some(0), Err(ProviderTrainingStop::NotOpen), 0),
    ] {
        let count = Cell::new(0);
        let result = run_provider_jobs_while_open(
            || close_after != Some(count.get()),
            || {
                count.set(count.get() + 1);
                Ok(count.get() <= 3)
            },
        );
        assert_eq!(result, expected, "{case}");
        assert_eq!(count.get(), calls, "{case}");
    }
}
