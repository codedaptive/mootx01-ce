/// Parse a port-file body (the daemon writes the decimal port, possibly with a
/// trailing newline). Pure, for testability. `None` for empty/zero/non-numeric.
pub(super) fn parse_port_file_contents(raw: &str) -> Option<u16> {
    raw.trim().parse::<u16>().ok().filter(|&p| p != 0)
}
