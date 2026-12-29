use std::io::Write;

pub(super) struct WriteSseSink<W: Write>(pub(super) W);
