pub(super) fn parse_two_numeric(value: &str, separator: char) -> Option<(u32, u32)> {
    let mut pieces = value.split(separator);
    let first = pieces.next()?.parse().ok()?;
    let second = pieces.next()?.parse().ok()?;
    if pieces.next().is_some() { return None; }
    Some((first, second))
}

pub(super) fn parse_three_numeric(value: &str, separator: char) -> Option<(u32, u32, u32)> {
    let mut pieces = value.split(separator);
    let year = pieces.next()?.parse().ok()?;
    let month = pieces.next()?.parse().ok()?;
    let day = pieces.next()?.parse().ok()?;
    if pieces.next().is_some() { return None; }
    Some((year, month, day))
}

pub(super) fn ordinal(value: &str) -> Option<u32> {
    let value = value.strip_suffix("st").or_else(|| value.strip_suffix("nd"))
        .or_else(|| value.strip_suffix("rd")).or_else(|| value.strip_suffix("th"))
        .or_else(|| value.strip_suffix("er"))
        .unwrap_or(value);
    if value.is_empty() || value.len() > 2 { return None; }
    value.parse().ok()
}

pub(super) fn month_number(value: &str) -> Option<u32> {
    Some(match value {
        "january" | "jan" | "enero" | "janvier" | "januar" | "gennaio" | "janeiro" => 1,
        "february" | "feb" | "febrero" | "février" | "fevrier" | "februar" | "febbraio" | "fevereiro" => 2,
        "march" | "mar" | "marzo" | "mars" | "märz" | "maerz" | "março" | "marco" => 3,
        "april" | "apr" | "abril" | "avril" | "aprile" => 4,
        "may" | "mayo" | "mai" | "maggio" | "maio" => 5,
        "june" | "jun" | "junio" | "juin" | "juni" | "giugno" | "junho" => 6,
        "july" | "jul" | "julio" | "juillet" | "juli" | "luglio" | "julho" => 7,
        "august" | "aug" | "agosto" | "août" | "aout" => 8,
        "september" | "sep" | "sept" | "septiembre" | "setiembre" | "septembre" | "settembre" | "setembro" => 9,
        "october" | "oct" | "octubre" | "octobre" | "oktober" | "ottobre" | "outubro" => 10,
        "november" | "nov" | "noviembre" | "novembre" | "novembro" => 11,
        "december" | "dec" | "diciembre" | "décembre" | "decembre" | "dezember" | "dicembre" | "dezembro" => 12,
        _ => return None,
    })
}

pub(super) fn valid_month_day(month: u32, day: u32) -> bool {
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 29,
        _ => return false,
    };
    (1..=days).contains(&day)
}

pub(super) fn valid_date(year: u32, month: u32, day: u32) -> bool {
    if !(1..=9999).contains(&year) || !valid_month_day(month, day) { return false; }
    if month != 2 || day != 29 { return true; }
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}
