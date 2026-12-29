// codechi:test rit
use super::*;
use FactExtractionError::*;

type Row = (&'static str, [Result<u8, FactExtractionError>; 2], [Result<u8, FactExtractionError>; 2], usize);

#[test]
fn kept_load_keeps_a_load_and_an_invalid_failure_and_passes_an_unavailable_one() {
    let rows: [Row; 5] = [
        ("loaded", [Ok(7), Ok(9)], [Ok(7), Ok(7)], 1),
        ("invalid", [Err(InvalidRequest("bad manifest".into())), Ok(9)],
            [Err(InvalidRequest("bad manifest".into())), Err(InvalidRequest("bad manifest".into()))], 1),
        ("inference failed", [Err(InferenceFailed("session died".into())), Ok(9)],
            [Err(InvalidRequest("inference failed: session died".into())), Err(InvalidRequest("inference failed: session died".into()))], 1),
        ("timed out", [Err(TimedOut("30s".into())), Ok(9)],
            [Err(InvalidRequest("extractor timed out: 30s".into())), Err(InvalidRequest("extractor timed out: 30s".into()))], 1),
        ("unavailable", [Err(Unavailable("no model file".into())), Ok(9)], [Err(Unavailable("no model file".into())), Ok(9)], 2),
    ];
    for (name, loads, expected, count) in rows {
        let kept = KeptLoad::new();
        let mut loads = loads.into_iter();
        let mut calls = 0;
        let mut call = || kept.get_or_load(|| { calls += 1; loads.next().unwrap_or(Ok(0)) });
        let results = [call(), call()];
        assert_eq!(results, expected, "{name}");
        assert_eq!(calls, count, "{name}");
    }
}
