/// One bounded read, distinguishing valid text, invalid UTF-8, oversize and EOF.
pub(crate) enum BoundedLine {
    Eof,
    Line(String),
    NotUtf8,
    OverCap { terminated: bool },
}
