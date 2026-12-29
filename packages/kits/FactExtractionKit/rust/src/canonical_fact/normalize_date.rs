use super::date_parts::{month_number, ordinal, parse_three_numeric, parse_two_numeric, valid_date, valid_month_day};
use super::date_value::DateValue;
use super::CanonicalTemporalPrecision;

pub(super) fn normalize_date(input: &str) -> Option<DateValue> {
    let value = input.to_lowercase();
    if value.contains(':') { return normalize_date_time(&value); }
    if let Some(day_part)=value.strip_suffix('日') {
        let (year,month_day)=match day_part.split_once('年') {
            Some((year,rest)) => (Some(year.parse::<u32>().ok()?),rest), None => (None,day_part),
        };
        let (month,day)=month_day.split_once('月')?;
        let (month,day)=(month.parse::<u32>().ok()?,day.parse::<u32>().ok()?);
        return match year {
            Some(year) if valid_date(year,month,day) => Some(DateValue {value:format!("{year:04}-{month:02}-{day:02}"),precision:CanonicalTemporalPrecision::Day}),
            None if valid_month_day(month,day) => Some(DateValue {value:format!("--{month:02}-{day:02}"),precision:CanonicalTemporalPrecision::MonthDay}),
            _ => None,
        };
    }
    if let Some((year, month, day)) = parse_three_numeric(&value, '-') {
        if valid_date(year, month, day) {
            return Some(DateValue { value: format!("{year:04}-{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::Day });
        }
    }
    if let Some((month, day)) = value.strip_prefix("--").and_then(|part| parse_two_numeric(part, '-')) {
        if valid_month_day(month, day) {
            return Some(DateValue { value: format!("--{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::MonthDay });
        }
    }
    if let Some((year, month)) = parse_two_numeric(&value, '-') {
        if (1..=9999).contains(&year) && (1..=12).contains(&month) {
            return Some(DateValue { value: format!("{year:04}-{month:02}"), precision: CanonicalTemporalPrecision::Month });
        }
    }
    if value.len() == 4 && value.bytes().all(|byte| byte.is_ascii_digit()) {
        let year: u32 = value.parse().ok()?;
        if (1..=9999).contains(&year) {
            return Some(DateValue { value: format!("{year:04}"), precision: CanonicalTemporalPrecision::Year });
        }
    }

    let cleaned = value.replace(',', " ");
    let tokens: Vec<String> = cleaned.split_whitespace()
        .map(|part| part.trim_matches(|character: char| character.is_ascii_punctuation()).to_owned())
        .filter(|part| !part.is_empty() && !["de", "del"].contains(&part.as_str())).collect();
    if tokens.is_empty() { return None; }

    let first_month = month_number(&tokens[0]);
    let second_month = tokens.get(1).and_then(|token| month_number(token));
    if let (Some(month), Some(day)) = (first_month, tokens.get(1).and_then(|token| ordinal(token))) {
        if valid_month_day(month, day) {
            if tokens.len() == 2 {
                return Some(DateValue { value: format!("--{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::MonthDay });
            }
            if tokens.len() == 3 {
                let year: u32 = tokens[2].parse().ok()?;
                if valid_date(year, month, day) {
                    return Some(DateValue { value: format!("{year:04}-{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::Day });
                }
            }
            return None;
        }
    }
    if let (Some(day), Some(month)) = (ordinal(&tokens[0]), second_month) {
        if valid_month_day(month, day) {
            if tokens.len() == 2 {
                return Some(DateValue { value: format!("--{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::MonthDay });
            }
            if tokens.len() == 3 {
                let year: u32 = tokens[2].parse().ok()?;
                if valid_date(year, month, day) {
                    return Some(DateValue { value: format!("{year:04}-{month:02}-{day:02}"), precision: CanonicalTemporalPrecision::Day });
                }
            }
            return None;
        }
    }
    if tokens.len() == 2 && tokens[1].len() == 4 {
        if let (Some(month), Ok(year)) = (first_month, tokens[1].parse::<u32>()) {
            if (1..=9999).contains(&year) {
                return Some(DateValue { value: format!("{year:04}-{month:02}"), precision: CanonicalTemporalPrecision::Month });
            }
        }
    }
    None
}

// Localized date words feed the same calendar checks as date-only facts.
// The clock must be explicit; neither a timezone nor seconds are invented.
fn normalize_date_time(value:&str)->Option<DateValue> {
    let colon=value.find(':')?;
    let start=value[..colon].char_indices().rev().find(|(_,c)|!c.is_ascii_digit()).map_or(0,|(i,c)|i+c.len_utf8());
    if start==colon || start==0 {return None;}
    let mut date=value[..start].trim();
    for connector in [" a las"," alle"," às"," à"," um"," at","t"] {
        if let Some(prefix)=date.strip_suffix(connector) {date=prefix.trim();break;}
    }
    let date=normalize_date(date)?;
    if !matches!(date.precision,CanonicalTemporalPrecision::Day|CanonicalTemporalPrecision::MonthDay) {return None;}
    let rest=&value[start..];
    let clock_end=rest.find(|c:char|!c.is_ascii_digit() && c!=':').unwrap_or(rest.len());
    let pieces:Vec<_>=rest[..clock_end].split(':').collect();
    if !(2..=3).contains(&pieces.len()) || pieces[0].is_empty() || pieces[0].len()>2
        || pieces[1..].iter().any(|p|p.len()!=2) {return None;}
    let numbers:Vec<u32>=pieces.iter().map(|p|p.parse()).collect::<Result<_,_>>().ok()?;
    if numbers[0]>23 || numbers[1]>59 || numbers.get(2).is_some_and(|s|*s>59) {return None;}
    let zone=normalize_zone(rest[clock_end..].trim())?;
    let clock=if numbers.len()==3 {format!("{:02}:{:02}:{:02}",numbers[0],numbers[1],numbers[2])}
        else {format!("{:02}:{:02}",numbers[0],numbers[1])};
    Some(DateValue {value:format!("{}T{}{}",date.value,clock,zone),precision:if numbers.len()==3 {
        CanonicalTemporalPrecision::Second }else{CanonicalTemporalPrecision::Minute}})
}

fn normalize_zone(zone:&str)->Option<String> {
    if zone.is_empty() {return Some(String::new());}
    if ["z","utc","gmt"].contains(&zone) {return Some("Z".into());}
    let zone=zone.strip_prefix("utc").or_else(||zone.strip_prefix("gmt")).unwrap_or(zone).trim();
    let sign=zone.chars().next()?;
    if !matches!(sign,'+'|'-') || zone.len()!=6 || zone.as_bytes()[3]!=b':' {return None;}
    let hours=zone.get(1..3)?.parse::<u32>().ok()?;
    let minutes=zone.get(4..6)?.parse::<u32>().ok()?;
    if hours>14 || minutes>59 || (hours==14 && minutes!=0) {return None;}
    Some(zone.into())
}
