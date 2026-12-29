use super::HTTPResponse;
use crate::POSIXSocket;
use std::collections::HashMap;
use std::os::unix::io::RawFd;

const PRIORITY: [&str; 2] = ["Content-Type", "Content-Length"];

impl HTTPResponse {
    pub fn send(&self, fd: RawFd) {
        let mut headers: HashMap<&str, String> = self
            .headers
            .iter()
            .filter(|(key, _)| key.to_lowercase() != "content-length")
            .map(|(key, value)| (key.as_str(), value.clone()))
            .collect();
        headers.insert("Content-Length", self.body.len().to_string());

        let mut head = format!("HTTP/1.1 {} {}\r\n", self.status, Self::reason(self.status));
        for key in PRIORITY {
            if let Some(value) = headers.get(key) {
                head.push_str(&format!("{key}: {value}\r\n"));
            }
        }
        let mut rest: Vec<(&str, &String)> =
            headers.iter().filter(|(key, _)| !PRIORITY.contains(key)).map(|(key, value)| (*key, value)).collect();
        rest.sort_unstable_by_key(|(key, _)| *key);
        for (key, value) in rest {
            head.push_str(&format!("{key}: {value}\r\n"));
        }
        head.push_str("Connection: close\r\n\r\n");

        let mut data = head.into_bytes();
        data.extend_from_slice(&self.body);
        POSIXSocket::send_all(fd, &data);
    }
}
