use core::ops::RangeInclusive;

use super::JsonWholeNumberError;

const MAX_EXPONENT_MAGNITUDE: i128 = 127;

struct NumberParts<'a> {
    negative: bool,
    integer: &'a [u8],
    fraction: &'a [u8],
    exponent: i128,
}

/// Reads the text of one JSON number exactly into a whole number within `range`.
///
/// `text` is the RFC 8259 number token alone, with no surrounding whitespace. The value is
/// computed in decimal, so `9007199254740993.0` and `1.5e1` decode exactly and `-0` decodes as 0.
///
/// # Errors
///
/// Checked in this order: `Malformed` when `text` is not a JSON number, `ExponentTooLarge` when
/// the written exponent's magnitude exceeds 127, `Fraction` when the number is not whole,
/// `OutOfRange` when it lies outside `range`.
pub fn decode_json_whole_number(
    text: &[u8],
    range: RangeInclusive<i128>,
) -> Result<i128, JsonWholeNumberError> {
    let parts = number_parts(text).ok_or(JsonWholeNumberError::Malformed)?;
    if parts.exponent.abs() > MAX_EXPONENT_MAGNITUDE {
        return Err(JsonWholeNumberError::ExponentTooLarge);
    }
    let magnitude = whole_magnitude(&parts)?;
    let value = if parts.negative {
        0i128.checked_sub_unsigned(magnitude)
    } else {
        i128::try_from(magnitude).ok()
    };
    value
        .filter(|value| range.contains(value))
        .ok_or(JsonWholeNumberError::OutOfRange)
}

fn whole_magnitude(parts: &NumberParts<'_>) -> Result<u128, JsonWholeNumberError> {
    let digits = parts.integer.iter().chain(parts.fraction);
    let total = parts.integer.len() + parts.fraction.len();
    let trailing = digits.clone().rev().take_while(|digit| **digit == b'0').count();
    if trailing == total {
        return Ok(0);
    }
    let leading = digits.clone().take_while(|digit| **digit == b'0').count();
    let significant = total - leading - trailing;
    let scale = parts.exponent - parts.fraction.len() as i128 + trailing as i128;
    if scale < 0 {
        return Err(JsonWholeNumberError::Fraction);
    }
    let significand = digits
        .skip(leading)
        .take(significant)
        .try_fold(0u128, |value, digit| {
            value.checked_mul(10)?.checked_add(u128::from(digit - b'0'))
        });
    let power = u32::try_from(scale)
        .ok()
        .and_then(|scale| 10u128.checked_pow(scale));
    significand
        .zip(power)
        .and_then(|(significand, power)| significand.checked_mul(power))
        .ok_or(JsonWholeNumberError::OutOfRange)
}

fn number_parts(text: &[u8]) -> Option<NumberParts<'_>> {
    let (negative, rest) = match text {
        [b'-', rest @ ..] => (true, rest),
        _ => (false, text),
    };
    let (integer, rest) = split_digits(rest)?;
    if matches!(integer, [b'0', _, ..]) {
        return None;
    }
    let (fraction, rest) = match rest {
        [b'.', rest @ ..] => split_digits(rest)?,
        _ => rest.split_at(0),
    };
    let exponent = match rest {
        [] => 0,
        [b'e' | b'E', rest @ ..] => signed_exponent(rest)?,
        _ => return None,
    };
    Some(NumberParts { negative, integer, fraction, exponent })
}

fn signed_exponent(text: &[u8]) -> Option<i128> {
    let (sign, rest) = match text {
        [b'-', rest @ ..] => (-1, rest),
        [b'+', rest @ ..] => (1, rest),
        _ => (1, text),
    };
    let (digits, rest) = split_digits(rest)?;
    if !rest.is_empty() {
        return None;
    }
    let magnitude = digits.iter().fold(0i128, |value, digit| {
        (value * 10 + i128::from(digit - b'0')).min(MAX_EXPONENT_MAGNITUDE + 1)
    });
    Some(sign * magnitude)
}

fn split_digits(text: &[u8]) -> Option<(&[u8], &[u8])> {
    let count = text.iter().take_while(|byte| byte.is_ascii_digit()).count();
    (count > 0).then(|| text.split_at(count))
}
