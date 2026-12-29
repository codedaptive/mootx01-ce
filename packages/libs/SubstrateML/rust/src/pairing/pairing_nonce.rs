// pairing/pairing_nonce.rs
//
// `PairingNonce`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingNonce {
    pub bytes: [u8; 32],
}
