use super::{HTTPHeadRefusal, HTTPRequest};

impl HTTPRequest {
    pub fn parse_head_throwing(head: &[u8]) -> Result<HTTPRequest, HTTPHeadRefusal> {
        if !head.ends_with(b"\r\n\r\n") {
            return Err(HTTPHeadRefusal::MissingTerminator);
        }
        let text = std::str::from_utf8(head).map_err(|_| HTTPHeadRefusal::NotUTF8)?;
        if let Some(refusal) = Self::bare_line_break(head, false) {
            return Err(refusal);
        }
        let mut pieces: Vec<&str> = text.split('\n').collect();
        pieces.pop();
        let lines: Vec<&str> = pieces
            .iter()
            .map(|piece| piece.strip_suffix('\r').unwrap_or(piece))
            .collect();
        let parts: Vec<&str> = lines[0].split(' ').filter(|part| !part.is_empty()).collect();
        let [method, target, ..] = parts[..] else {
            return Err(HTTPHeadRefusal::ShortRequestLine);
        };
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let (headers, content_length) = Self::parse_headers(&lines[1..])?;
        Ok(HTTPRequest::new(
            method.to_string(),
            path.to_string(),
            query.to_string(),
            headers,
            Vec::new(),
            content_length,
        ))
    }
}
