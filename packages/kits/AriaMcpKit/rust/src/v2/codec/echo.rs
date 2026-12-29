/// A caller-supplied value or name quoted in an error message, capped at 64
/// chars (Unicode scalars) plus `…` so an error never reflects an unbounded
/// input.
pub fn echo(value: &str) -> String {
    if value.chars().count() <= 64 {
        return value.to_owned();
    }
    let mut capped: String = value.chars().take(64).collect();
    capped.push('…');
    capped
}
