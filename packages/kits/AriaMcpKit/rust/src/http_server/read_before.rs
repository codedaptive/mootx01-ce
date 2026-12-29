use std::io::Read;
use std::net::TcpStream;
use std::time::Instant;

pub(super) fn read_before(stream: &mut TcpStream, deadline: Instant, tmp: &mut [u8]) -> Option<usize> {
    let remaining = deadline.checked_duration_since(Instant::now()).filter(|left| !left.is_zero())?;
    stream.set_read_timeout(Some(remaining)).ok()?;
    stream.read(tmp).ok()
}
