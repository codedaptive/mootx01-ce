//! The timestamp-prefix transform.

use super::counter::Counter;
use super::time_intro::TIME_INTRO;
use super::decimal::decimal;
use super::fences::fence_step;
use super::gated::gated;
use super::lines::lines;

const TIME_BOUNDARY: &str = "--- Original-order text ---\n";

fn timestamp_prefix(line: &str) -> Option<(String, &str, usize)> {
    let mut it = line.char_indices();
    let mut end = 0;
    let mut date_end = 0;
    let mut time_start = 0;
    let mut time_end = 0;
    for i in 0..18 {
        let (at, c) = it.next()?;
        let valid = match i {
            4 | 7 => c == '-',
            10 => c == 'T',
            13 => c == ':',
            16 => c == ' ',
            17 => c == '(',
            _ => decimal(c).is_some(),
        };
        if !valid {
            return None;
        }
        end = at + c.len_utf8();
        if i == 9 {
            date_end = end;
        }
        if i == 11 {
            time_start = at;
        }
        if i == 15 {
            time_end = end;
        }
    }
    let rest = &line[end..];
    let close = rest.find(')')?;
    if close == 0 || rest[..close].contains('\n') || !rest[close..].starts_with(") — ") {
        return None;
    }
    let end = end + close + ") — ".len();
    Some((
        format!("{}THH:MM{}", &line[..date_end], &line[time_end..end]),
        &line[time_start..time_end],
        end,
    ))
}

pub(super) fn timestamps(source: &str, count: &Counter<'_>) -> String {
    if source.contains("[T") || source.contains(TIME_INTRO) || source.contains(TIME_BOUNDARY) {
        return source.into();
    }
    let mut groups: Vec<(String, u64)> = Vec::new();
    let mut fence = None;
    for line in lines(source) {
        if fence_step(line, 2, &mut fence) || fence.is_some() {
            continue;
        }
        if let Some((template, _, _)) = timestamp_prefix(line) {
            if template.matches("HH:MM").count() != 1 {
                continue;
            }
            if let Some((_, n)) = groups.iter_mut().find(|(t, _)| *t == template) {
                *n += 1;
            } else {
                groups.push((template, 1));
            }
        }
    }
    let mut selected = Vec::new();
    let mut definitions = String::new();
    for (template, n) in groups {
        let id = selected.len() + 1;
        let definition = format!("T{id} = {}\n", serde_json::to_string(&template).unwrap());
        if n < 2
            || count(&definition) + n * count(&format!("[T{id} 00:00] "))
                >= n * count(&template.replace("HH:MM", "00:00"))
        {
            continue;
        }
        selected.push(template);
        definitions.push_str(&definition);
    }
    let mut body = String::new();
    fence = None;
    let mut changed = false;
    for line in lines(source) {
        if !fence_step(line, 2, &mut fence) && fence.is_none() {
            if let Some((template, time, end)) = timestamp_prefix(line) {
                if let Some(i) = selected.iter().position(|t| *t == template) {
                    body.push_str(&format!("[T{} {time}] {}", i + 1, &line[end..]));
                    changed = true;
                    continue;
                }
            }
        }
        body.push_str(line);
    }
    if !changed {
        return source.into();
    }
    gated(
        source,
        format!("{TIME_INTRO}{definitions}{TIME_BOUNDARY}{body}"),
        count,
    )
}
