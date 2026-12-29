/// Whether the parent upgrade holds the daemon: the marker's value is
/// exactly "1".
pub fn agents_held_by_parent(value: Option<&str>) -> bool {
    value == Some("1")
}
