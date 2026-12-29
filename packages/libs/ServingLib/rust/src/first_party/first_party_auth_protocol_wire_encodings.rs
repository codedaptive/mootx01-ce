use super::first_party_auth_protocol::FirstPartyAuthProtocol;

const BASE64URL_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

impl FirstPartyAuthProtocol {
    pub fn base64url_encode(bytes: &[u8]) -> String {
        let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let triple = chunk
                .iter()
                .enumerate()
                .fold(0u32, |acc, (index, byte)| acc | (u32::from(*byte) << (16 - 8 * index)));
            for position in 0..=chunk.len() {
                let sextet = (triple >> (18 - 6 * position)) & 0x3F;
                encoded.push(char::from(BASE64URL_ALPHABET[sextet as usize]));
            }
        }
        encoded
    }

    pub fn base64url_decode(string: &str) -> Option<Vec<u8>> {
        if string.is_empty() || string.len() % 4 == 1 {
            return None;
        }
        let sextets = string
            .bytes()
            .map(sextet_value)
            .collect::<Option<Vec<u32>>>()?;
        let mut decoded = Vec::with_capacity(sextets.len() * 3 / 4);
        for quantum in sextets.chunks(4) {
            let triple = quantum
                .iter()
                .enumerate()
                .fold(0u32, |acc, (index, sextet)| acc | (sextet << (18 - 6 * index)));
            for position in 0..quantum.len() - 1 {
                decoded.push(triple.to_be_bytes()[1 + position]);
            }
        }
        (Self::base64url_encode(&decoded) == string).then_some(decoded)
    }

    pub fn parse_sequence_header(raw: &str) -> Option<u64> {
        if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) || raw.starts_with('0') {
            return None;
        }
        raw.parse().ok()
    }

    pub fn format_sequence_header(sequence: u64) -> String {
        sequence.to_string()
    }
}

fn sextet_value(byte: u8) -> Option<u32> {
    BASE64URL_ALPHABET
        .iter()
        .position(|candidate| *candidate == byte)
        .and_then(|index| u32::try_from(index).ok())
}
