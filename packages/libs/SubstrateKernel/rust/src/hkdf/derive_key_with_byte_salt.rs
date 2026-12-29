use crate::sha256;

use super::{expand, extract};

pub fn derive_key_with_byte_salt(
    ikm: &[u8],
    salt: &[u8],
    info: &[u8],
    output_byte_count: usize,
) -> Vec<u8> {
    let mut prk = extract(salt, ikm);
    let okm = expand(&prk, info, output_byte_count);
    sha256::secure_zero(&mut prk);
    okm
}
