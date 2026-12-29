// swift_number_text.rs: a number in the text form Swift's JSONEncoder writes.

/// `value` as Swift's `JSONEncoder` writes a `Double`: `Double.description`
/// with a trailing `.0` dropped (swift-foundation `JSONEncoder` does exactly
/// that). Pinned by the shared fixture
/// `Tests/Fixtures/adr032033/P10-fdc-score-numbers.json`:
/// - The digits are the shortest that read back to `value` (`shortest_digits`).
///   When two such digit strings are equally close to `value`, the one whose
///   last digit is even is taken (0.5 + 2^-17 is `0.5000076293945312`, where
///   `{:e}` alone takes `...313`).
/// - Zero and every value with 1e-4 <= |value| <= 2^53 are decimal: `0`, `-0`,
///   `1`, `0.0001`, `9007199254740992`.
/// - Every other value is exponential with an explicit sign and at least two
///   exponent digits: `9.99e-05`, `1e-07`, `5e-324`, `9.007199254740994e+15`,
///   `1e+16`.
/// The lower bound is the shortest digits' decimal exponent (-4 or more is
/// decimal), so the largest double below 1e-4 (`9.999999999999999e-05`) is
/// exponential; the upper bound is on the value, so 2^53 + 2 is exponential.
pub(crate) fn swift_number_text(value: f64) -> std::io::Result<String> {
    // serde_json writes a non-finite `f64` as `null` itself, so `value` is
    // finite here.
    if value == 0.0 { return Ok(if value.is_sign_negative() { "-0".into() } else { "0".into() }); }
    let sign = if value < 0.0 { "-" } else { "" };
    let (digits, exponent) = shortest_digits(value.abs())?;
    // 2^53 = 9007199254740992, the largest value Swift prints in decimal.
    if exponent >= -4 && value.abs() <= 9_007_199_254_740_992.0 {
        let point = exponent + 1; // digits before the decimal point
        let text = if point <= 0 {
            format!("0.{}{digits}", "0".repeat(point.unsigned_abs() as usize))
        } else if point as usize >= digits.len() {
            format!("{digits}{}", "0".repeat(point as usize - digits.len()))
        } else {
            format!("{}.{}", &digits[..point as usize], &digits[point as usize..])
        };
        return Ok(format!("{sign}{text}"));
    }
    let mantissa = if digits.len() == 1 { digits.clone() } else { format!("{}.{}", &digits[..1], &digits[1..]) };
    Ok(format!("{sign}{mantissa}e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.unsigned_abs()))
}

/// The shortest decimal digits (no leading or trailing zero) and scientific
/// exponent that read back to the positive finite `value`, choosing the even
/// last digit when two shortest strings are equally close. Rust's
/// `{:e}` gives the shortest digits; the exact expansion (`{:.800e}`: a double
/// has at most 767 significant digits, so this prints it exactly) tells whether
/// `value` sits exactly halfway between that string's two neighbours at the
/// same length, and if so the even one is taken. A candidate that does not read
/// back to `value` is never used.
fn shortest_digits(value: f64) -> std::io::Result<(String, i32)> {
    let bad = |what: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, what.to_owned());
    let split = |text: String| -> std::io::Result<(String, i32)> {
        let (mantissa, exponent) = text.split_once('e').ok_or_else(|| bad("no exponent"))?;
        Ok((mantissa.replace('.', ""), exponent.parse().map_err(|_| bad("bad exponent"))?))
    };
    let (digits, exponent) = split(format!("{value:e}"))?;
    let (exact, exact_exponent) = split(format!("{value:.800e}"))?;
    let n = digits.len();
    if exact_exponent != exponent || exact.len() <= n { return Ok((digits, exponent)); }
    let rest = &exact[n..];
    if !(rest.starts_with('5') && rest[1..].bytes().all(|b| b == b'0')) { return Ok((digits, exponent)); }
    // A tie: `value` is halfway between the truncation and the next string up.
    let truncated = exact[..n].to_owned();
    let last = truncated.as_bytes()[n - 1] - b'0';
    let (mut chosen, chosen_exponent) = if last % 2 == 0 { (truncated, exponent) } else {
        // Add one in the last place, carrying.
        let mut bytes = truncated.into_bytes();
        let mut index = n;
        loop {
            if index == 0 { bytes.insert(0, b'1'); break; }
            index -= 1;
            if bytes[index] == b'9' { bytes[index] = b'0'; } else { bytes[index] += 1; break; }
        }
        let carried = bytes.len() > n;
        (String::from_utf8(bytes).map_err(|_| bad("digits"))?, exponent + i32::from(carried))
    };
    while chosen.len() > 1 && chosen.ends_with('0') { chosen.pop(); }
    let reads_back = format!("0.{chosen}e{}", chosen_exponent + 1)
        .parse::<f64>().is_ok_and(|parsed| parsed.to_bits() == value.to_bits());
    Ok(if reads_back { (chosen, chosen_exponent) } else { (digits, exponent) })
}
