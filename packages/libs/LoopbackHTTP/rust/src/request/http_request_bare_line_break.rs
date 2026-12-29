use super::{HTTPHeadRefusal, HTTPRequest};

const CR: u8 = 0x0D;
const LF: u8 = 0x0A;

impl HTTPRequest {
    pub fn bare_line_break(head: &[u8], partial: bool) -> Option<HTTPHeadRefusal> {
        let mut previous: u8 = 0;
        for &byte in head {
            if (byte == LF) != (previous == CR) {
                return Some(if byte == LF {
                    HTTPHeadRefusal::BareLF
                } else {
                    HTTPHeadRefusal::BareCR
                });
            }
            previous = byte;
        }
        (previous == CR && !partial).then_some(HTTPHeadRefusal::BareCR)
    }
}
