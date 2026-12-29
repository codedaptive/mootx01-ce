pub(crate) fn is_out_of_range_year_text(text: &str) -> bool {
    let bytes = text.as_bytes();
    let Some(&sign @ (b'+' | b'-')) = bytes.first() else {
        return false;
    };
    let digits = bytes[1..].iter().take_while(|b| b.is_ascii_digit()).count();
    if digits < 4 || (digits == 4 && sign == b'+') {
        return false;
    }
    let year = &bytes[1..1 + digits];
    instant_tail_is_valid(year, &bytes[1 + digits..]) && year_is_outside_range(sign, year)
}

fn instant_tail_is_valid(year: &[u8], rest: &[u8]) -> bool {
    if rest.len() < 15 || rest[0] != b'-' || rest[3] != b'-' || rest[6] != b'T' || rest[9] != b':' || rest[12] != b':' {
        return false;
    }
    let (Some(month), Some(day), Some(hour), Some(minute), Some(second)) =
        (two_digits(rest, 1), two_digits(rest, 4), two_digits(rest, 7), two_digits(rest, 10), two_digits(rest, 13))
    else {
        return false;
    };
    (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60
        && zone_is_valid(after_fraction(&rest[15..]))
}

fn after_fraction(rest: &[u8]) -> Option<&[u8]> {
    let Some((b'.', fraction)) = rest.split_first() else {
        return Some(rest);
    };
    let digits = fraction.iter().take_while(|b| b.is_ascii_digit()).count();
    (digits > 0).then(|| &fraction[digits..])
}

fn zone_is_valid(zone: Option<&[u8]>) -> bool {
    match zone {
        Some([b'Z']) => true,
        Some(offset @ [b'+' | b'-', _, _, b':', _, _]) => {
            two_digits(offset, 1).is_some_and(|hour| hour < 24) && two_digits(offset, 4).is_some_and(|minute| minute < 60)
        }
        _ => false,
    }
}

fn two_digits(bytes: &[u8], at: usize) -> Option<u32> {
    match (bytes.get(at), bytes.get(at + 1)) {
        (Some(tens @ b'0'..=b'9'), Some(ones @ b'0'..=b'9')) => Some(u32::from(tens - b'0') * 10 + u32::from(ones - b'0')),
        _ => None,
    }
}

fn days_in_month(year: &[u8], month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap_year(year: &[u8]) -> bool {
    let year_mod_400 = year.iter().fold(0u32, |acc, digit| (acc * 10 + u32::from(digit - b'0')) % 400);
    year_mod_400 % 4 == 0 && (year_mod_400 % 100 != 0 || year_mod_400 == 0)
}

fn year_is_outside_range(sign: u8, year: &[u8]) -> bool {
    let significant = year.iter().skip_while(|&&digit| digit == b'0').count();
    sign == b'-' || significant == 0 || significant > 4
}
