use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::JoinHandle;
use std::time::Duration;

pub(super) fn read_message(stream: &mut TcpStream) -> Result<(String, Vec<u8>), String> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = [0; 1024];
    let header_end = loop {
        let count = stream.read(&mut chunk).map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("connection closed before headers".into());
        }
        bytes.extend_from_slice(&chunk[..count]);
        if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            break end + 4;
        }
    };
    let header = String::from_utf8(bytes[..header_end].to_vec()).map_err(|e| e.to_string())?;
    let length = header.lines().skip(1).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length").then(|| value.trim().parse::<usize>())
    }).ok_or("missing content length")?.map_err(|e| e.to_string())?;
    while bytes.len() - header_end < length {
        let count = stream.read(&mut chunk).map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("connection closed before body".into());
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
    Ok((header, bytes[header_end..header_end + length].to_vec()))
}

pub(super) fn start() -> (SocketAddr, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let thread = std::thread::spawn(move || {
        for stream in listener.incoming().take(4) {
            let mut stream = stream.unwrap();
            let (header, body) = read_message(&mut stream).unwrap();
            assert!(header.starts_with("POST "));
            let request: serde_json::Value = serde_json::from_slice(&body).unwrap();
            let reply = match request["method"].as_str().unwrap() {
                "status" => r#"{"jsonrpc":"2.0","id":1,"result":"ok"}"#,
                "body" => r#"{"jsonrpc":"2.0","id":2,"result":{"value":"ready"}}"#,
                "bytes" => r#"{"jsonrpc":"2.0","id":3,"result":true}"#,
                "fields" => r#"{"jsonrpc":"2.0","id":4,"result":{"value":7}}"#,
                method => panic!("unexpected method: {method}"),
            };
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", reply.len(), reply).unwrap();
        }
    });
    (address, thread)
}
