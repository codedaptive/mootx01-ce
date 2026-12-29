// query_date_window/parse_query_date_expression.rs
//
// The `parse_query_date_expression` function.

use super::QueryDateParse;
use super::month_number::month_number;
use super::day_window::day_window;
use super::month_window::month_window;
use super::year_window::year_window;

/// Parses the first absolute date expression in a query. Grammar and
/// precedence are pinned by the golden tests below.
pub fn parse_query_date_expression(query: &str) -> QueryDateParse {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.to_lowercase().trim_matches(|c: char| ".,!?;:()'\"".contains(c)).to_string())
        .collect();

    let is_year = |n: i32| (1900..=2099).contains(&n);
    let is_day = |n: i32| (1..=31).contains(&n);

    // ISO date token anywhere: YYYY-MM-DD.
    for t in &tokens {
        if t.len() == 10 && t.as_bytes().get(4) == Some(&b'-') {
            let p: Vec<&str> = t.split('-').collect();
            if p.len() == 3 {
                if let (Ok(y), Ok(m), Ok(d)) =
                    (p[0].parse::<i32>(), p[1].parse::<u32>(), p[2].parse::<u32>())
                {
                    if is_year(y) && (1..=12).contains(&m) && is_day(d as i32) {
                        return QueryDateParse::Anchored(vec![day_window(y, m, d, t)]);
                    }
                }
            }
        }
    }

    for (i, t) in tokens.iter().enumerate() {
        let Some(month) = month_number(t) else { continue };
        let prev = if i > 0 { tokens[i - 1].as_str() } else { "" };
        let next = tokens.get(i + 1).map(String::as_str).unwrap_or("");
        let next2 = tokens.get(i + 2).map(String::as_str).unwrap_or("");
        // "8 May 2023"
        if let (Ok(d), Ok(y)) = (prev.parse::<i32>(), next.parse::<i32>()) {
            if is_day(d) && is_year(y) {
                return QueryDateParse::Anchored(vec![day_window(
                    y, month, d as u32, &format!("{prev} {t} {next}"))]);
            }
        }
        // "May 8, 2023"
        if let (Ok(d), Ok(y)) = (next.parse::<i32>(), next2.parse::<i32>()) {
            if is_day(d) && is_year(y) {
                return QueryDateParse::Anchored(vec![day_window(
                    y, month, d as u32, &format!("{t} {next} {next2}"))]);
            }
        }
        // "May 2023"
        if let Ok(y) = next.parse::<i32>() {
            if is_year(y) {
                return QueryDateParse::Anchored(vec![month_window(
                    y, month, &format!("{t} {next}"))]);
            }
        }
        // bare month → month-only (a day without a year also lands here;
        // day precision without a year would guess).
        return QueryDateParse::MonthOnly { month, matched_text: t.clone() };
    }

    // year-only
    for t in &tokens {
        if let Ok(y) = t.parse::<i32>() {
            if is_year(y) {
                return QueryDateParse::Anchored(vec![year_window(y, &y.to_string())]);
            }
        }
    }
    QueryDateParse::None
}
