use crate::basis_codec::BasisCodecError;

use super::BasisReader;

impl<'a> BasisReader<'a> {
    /// Create a reader over `bytes`.
    pub fn new(bytes: &'a [u8]) -> Self {
        BasisReader { bytes, cursor: 0 }
    }

    /// Number of unread bytes remaining.
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.cursor
    }

    /// Read a single raw byte, or error if the buffer is exhausted.
    pub fn read_byte(&mut self) -> Result<u8, BasisCodecError> {
        if self.cursor + 1 > self.bytes.len() {
            return Err(BasisCodecError::Truncated(format!(
                "reading byte at offset {}",
                self.cursor
            )));
        }
        let b = self.bytes[self.cursor];
        self.cursor += 1;
        Ok(b)
    }

    /// Read 4 magic bytes and verify they equal `expected`. Errors on
    /// truncation or magic mismatch (wrong provider / corrupted header).
    pub fn expect_magic(&mut self, expected: &[u8; 4]) -> Result<(), BasisCodecError> {
        if self.cursor + 4 > self.bytes.len() {
            return Err(BasisCodecError::Truncated("reading magic".to_string()));
        }
        let got = &self.bytes[self.cursor..self.cursor + 4];
        self.cursor += 4;
        if got != expected {
            return Err(BasisCodecError::MagicMismatch(format!(
                "expected {expected:?}, got {got:?}"
            )));
        }
        Ok(())
    }

    /// Read the format-version byte and verify it is `expected`. An unknown
    /// version is rejected so a future on-disk format is never silently
    /// misread (the open-path gate relies on this).
    pub fn expect_version(&mut self, expected: u8) -> Result<(), BasisCodecError> {
        let v = self.read_byte()?;
        if v != expected {
            return Err(BasisCodecError::UnsupportedVersion(format!(
                "version {v} (expected {expected})"
            )));
        }
        Ok(())
    }

    /// Read a little-endian u32, or error on truncation.
    pub fn read_u32(&mut self) -> Result<u32, BasisCodecError> {
        if self.cursor + 4 > self.bytes.len() {
            return Err(BasisCodecError::Truncated(format!(
                "reading u32 at offset {}",
                self.cursor
            )));
        }
        let mut buf = [0u8; 4];
        buf.copy_from_slice(&self.bytes[self.cursor..self.cursor + 4]);
        self.cursor += 4;
        Ok(u32::from_le_bytes(buf))
    }

    /// Read a little-endian u64, or error on truncation.
    pub fn read_u64(&mut self) -> Result<u64, BasisCodecError> {
        if self.cursor + 8 > self.bytes.len() {
            return Err(BasisCodecError::Truncated(format!(
                "reading u64 at offset {}",
                self.cursor
            )));
        }
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&self.bytes[self.cursor..self.cursor + 8]);
        self.cursor += 8;
        Ok(u64::from_le_bytes(buf))
    }

    /// Read an f32 from its little-endian IEEE-754 bit pattern.
    pub fn read_f32(&mut self) -> Result<f32, BasisCodecError> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    /// Read a UTF-8 string (u32 LE length prefix, then bytes).
    pub fn read_string(&mut self) -> Result<String, BasisCodecError> {
        let len = self.read_u32()? as usize;
        if self.cursor + len > self.bytes.len() {
            return Err(BasisCodecError::Truncated(format!(
                "reading string of length {len}"
            )));
        }
        let slice = &self.bytes[self.cursor..self.cursor + len];
        self.cursor += len;
        String::from_utf8(slice.to_vec())
            .map_err(|e| BasisCodecError::InvalidUtf8(e.to_string()))
    }

}
