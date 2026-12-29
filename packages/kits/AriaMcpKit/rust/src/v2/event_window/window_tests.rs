// codechi:test rit
use serving_lib::JsonValue;

use super::{configure, parse_bound, window, CallGuard, START_KEY};

/// Dates, instants and open ends parse; the rest is invalid and names
/// the argument.
#[test]
fn parses_dates_instants_open_ends_and_rejects_the_rest() {
    let _guard = CallGuard::new();
    configure(Some(JsonValue::String("2024-06-01".into())), Some(JsonValue::String("2024-06-01".into())));
    let day = window().expect("valid").expect("a window");
    assert!(day.contains(parse_bound("2024-06-01T00:00:00Z", false).unwrap()));
    assert!(day.contains(parse_bound("2024-06-01T23:59:59Z", false).unwrap()));
    assert!(!day.contains(parse_bound("2024-06-02T00:00:00Z", false).unwrap()));
    assert_eq!(day.filters().len(), 2);

    configure(None, Some(JsonValue::String("2020-01-01T12:00:00.500Z".into())));
    let open = window().expect("valid").expect("an end alone is a window");
    assert!(open.start_millis.is_none() && open.filters().len() == 1);

    configure(None, None);
    assert_eq!(window(), Ok(None));

    configure(Some(JsonValue::String("June 2024".into())), None);
    assert_eq!(window().unwrap_err().path, START_KEY);

    configure(Some(JsonValue::String("2024-06-02".into())), Some(JsonValue::String("2024-06-01".into())));
    assert_eq!(window().unwrap_err().path, START_KEY, "inverted bounds are invalid");
}
