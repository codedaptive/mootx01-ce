//! QueryDateWindow — deterministic absolute-date-expression parsing for the
//! temporal_recall recipe. Pure string→window computation: no clock, no locale.

mod query_date_parse;
mod month_number;
mod days_in;
mod day_window;
mod month_window;
mod year_window;
mod expand_month_only;
mod parse_query_date_expression;
mod padded_window;
mod shift_iso_day;
mod window_contains;
mod is_date_seeking_query;

pub use query_date_parse::QueryDateParse;
pub use expand_month_only::expand_month_only;
pub use parse_query_date_expression::parse_query_date_expression;
pub use padded_window::padded_window;
pub use shift_iso_day::shift_iso_day;
pub use window_contains::window_contains;
pub use is_date_seeking_query::is_date_seeking_query;

/// One inclusive UTC window an absolute date expression names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryDateWindow {
    /// Inclusive window start, "YYYY-MM-DDT00:00:00Z" form.
    pub start: String,
    /// Inclusive window end, "YYYY-MM-DDT23:59:59Z" form.
    pub end: String,
    /// The query substring the window was parsed from (diagnostic).
    pub matched_text: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    // Golden pins for the parser grammar.
    #[test]
    fn day_month_year_pins() {
        assert_eq!(
            parse_query_date_expression("What happened on 8 May 2023 at the fair?"),
            QueryDateParse::Anchored(vec![QueryDateWindow {
                start: "2023-05-08T00:00:00Z".into(),
                end: "2023-05-08T23:59:59Z".into(),
                matched_text: "8 may 2023".into(),
            }]));
        assert_eq!(
            parse_query_date_expression("The 2023-05-08 entry"),
            QueryDateParse::Anchored(vec![QueryDateWindow {
                start: "2023-05-08T00:00:00Z".into(),
                end: "2023-05-08T23:59:59Z".into(),
                matched_text: "2023-05-08".into(),
            }]));
    }

    #[test]
    fn month_year_leap_pin() {
        assert_eq!(
            parse_query_date_expression("back in February 2024"),
            QueryDateParse::Anchored(vec![QueryDateWindow {
                start: "2024-02-01T00:00:00Z".into(),
                end: "2024-02-29T23:59:59Z".into(),
                matched_text: "february 2024".into(),
            }]));
    }

    #[test]
    fn month_only_pin() {
        assert_eq!(
            parse_query_date_expression("When did Melanie go camping in July?"),
            QueryDateParse::MonthOnly { month: 7, matched_text: "july".into() });
        assert_eq!(
            expand_month_only(7, "july", 2022..=2023),
            vec![
                QueryDateWindow { start: "2022-07-01T00:00:00Z".into(),
                                  end: "2022-07-31T23:59:59Z".into(),
                                  matched_text: "july".into() },
                QueryDateWindow { start: "2023-07-01T00:00:00Z".into(),
                                  end: "2023-07-31T23:59:59Z".into(),
                                  matched_text: "july".into() },
            ]);
    }

    #[test]
    fn year_only_and_none() {
        assert_eq!(
            parse_query_date_expression("everything from 2023"),
            QueryDateParse::Anchored(vec![QueryDateWindow {
                start: "2023-01-01T00:00:00Z".into(),
                end: "2023-12-31T23:59:59Z".into(),
                matched_text: "2023".into(),
            }]));
        assert_eq!(parse_query_date_expression("What is Melanie's favorite song?"),
                   QueryDateParse::None);
        assert_eq!(parse_query_date_expression("mayonnaise recipes and marching bands"),
                   QueryDateParse::None);
    }

    #[test]
    fn day_without_year_is_month_only() {
        assert_eq!(
            parse_query_date_expression("they met on 8 May at the market"),
            QueryDateParse::MonthOnly { month: 5, matched_text: "may".into() });
    }

    #[test]
    fn date_seeking_pins() {
        assert!(is_date_seeking_query("When did Melanie go camping?"));
        assert!(is_date_seeking_query("What date was the gala in Boston?"));
        assert!(is_date_seeking_query("how long ago did they meet"));
        assert!(!is_date_seeking_query("Which city was Calvin at on October 3, 2023?"));
        assert!(!is_date_seeking_query("What is Melanie's favorite song?"));
    }

    #[test]
    fn padded_window_pins() {
        let w = QueryDateWindow { start: "2023-10-03T00:00:00Z".into(),
                                  end: "2023-10-03T23:59:59Z".into(),
                                  matched_text: "x".into() };
        let p1 = padded_window(&w, 1);
        assert_eq!(p1.start, "2023-10-02T00:00:00Z");
        assert_eq!(p1.end, "2023-10-04T23:59:59Z");
        let feb = QueryDateWindow { start: "2024-03-01T00:00:00Z".into(),
                                    end: "2024-03-01T23:59:59Z".into(),
                                    matched_text: "x".into() };
        let p2 = padded_window(&feb, 1);
        assert_eq!(p2.start, "2024-02-29T00:00:00Z");
        assert_eq!(p2.end, "2024-03-02T23:59:59Z");
        let jan = QueryDateWindow { start: "2023-01-05T00:00:00Z".into(),
                                    end: "2023-01-05T23:59:59Z".into(),
                                    matched_text: "x".into() };
        let p3 = padded_window(&jan, 10);
        assert_eq!(p3.start, "2022-12-26T00:00:00Z");
        assert_eq!(p3.end, "2023-01-15T23:59:59Z");
        assert_eq!(padded_window(&w, 0), w);
    }

    #[test]
    fn containment_inclusive() {
        let w = QueryDateWindow { start: "2023-07-01T00:00:00Z".into(),
                                  end: "2023-07-31T23:59:59Z".into(),
                                  matched_text: "july".into() };
        assert!(window_contains(&w, "2023-07-17T14:31:00Z"));
        assert!(window_contains(&w, "2023-07-01T00:00:00Z"));
        assert!(!window_contains(&w, "2023-08-01T00:00:00Z"));
    }
}
