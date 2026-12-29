// codechi:test zit
use std::cell::Cell;
use std::io::{self, Read};
use std::rc::Rc;
use super::manager_lane_transport_error::ManagerLaneTransportError;
use super::read_lane_reply::read_lane_reply;

struct CountingReader { data: Vec<u8>, offset: usize, consumed: Rc<Cell<usize>> }
impl Read for CountingReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() || self.offset == self.data.len() { return Ok(0); }
        buffer[0] = self.data[self.offset];
        self.offset += 1;
        self.consumed.set(self.offset);
        Ok(1)
    }
}

fn reply(head: &str, body: &[u8]) -> Vec<u8> {
    let mut data = format!("HTTP/1.1 200 OK\r\n{head}\r\n").into_bytes();
    data.extend_from_slice(body);
    data
}

#[test]
fn exactly_limit_is_accepted() {
    let body = vec![b'a'; 16_384];
    let response = read_lane_reply(reply("Content-Length: 16384\r\n", &body).as_slice()).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, body);
}

#[test]
fn over_limit_stream_throws() {
    assert!(matches!(read_lane_reply(reply("", &vec![b'a'; 16_385]).as_slice()), Err(ManagerLaneTransportError::TooLarge)));
}

#[test]
fn over_limit_expected_length_throws_before_reading() {
    let head = b"HTTP/1.1 200 OK\r\nContent-Length: 16385\r\n\r\n";
    let consumed = Rc::new(Cell::new(0));
    let mut data = head.to_vec();
    data.push(b'a');
    let reader = CountingReader { data, offset: 0, consumed: consumed.clone() };
    assert!(matches!(read_lane_reply(reader), Err(ManagerLaneTransportError::TooLarge)));
    assert_eq!(consumed.get(), head.len());
}

#[test]
fn unknown_length_is_accepted() {
    assert_eq!(read_lane_reply(reply("", &[0,1,2,3,4,5,6,7,8,9]).as_slice()).unwrap().body, [0,1,2,3,4,5,6,7,8,9]);
}

#[test]
fn empty_body_is_accepted() {
    assert!(read_lane_reply(reply("Content-Length: 0\r\n", &[]).as_slice()).unwrap().body.is_empty());
}

#[test]
fn chunked_body_is_decoded() {
    let response = read_lane_reply(reply("Transfer-Encoding: chunked\r\n", b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n").as_slice()).unwrap();
    assert_eq!(response.body, b"abcde");
}

#[test]
fn chunked_body_over_cap_is_refused() {
    let mut body = b"4001\r\n".to_vec();
    body.extend_from_slice(&vec![b'a'; 16_385]);
    body.extend_from_slice(b"\r\n0\r\n\r\n");
    assert!(matches!(read_lane_reply(reply("Transfer-Encoding: chunked\r\n", &body).as_slice()), Err(ManagerLaneTransportError::TooLarge)));
}

#[test]
fn retry_after_header_survives_parsing() {
    let response = read_lane_reply(b"HTTP/1.1 429 Too Many Requests\r\nretry-after: 30\r\nContent-Length: 0\r\n\r\n".as_slice()).unwrap();
    assert_eq!(response.status, 429);
    assert_eq!(response.header("Retry-After"), Some("30"));
}
