use super::malformed;
use crate::error::CorpusKitResult;

pub(super) struct FrameReader<'a> {
    pub(super) remaining: &'a [u8],
}

impl<'a> FrameReader<'a> {
    fn take(&mut self, count: usize) -> CorpusKitResult<&'a [u8]> {
        if count > self.remaining.len() {
            return Err(malformed("truncated accounting frame"));
        }
        let (value, remaining) = self.remaining.split_at(count);
        self.remaining = remaining;
        Ok(value)
    }

    pub(super) fn header(&mut self, expected: &[u8]) -> CorpusKitResult<()> {
        if self.take(expected.len())? != expected {
            return Err(malformed("unsupported accounting frame magic or version"));
        }
        Ok(())
    }

    fn length(&mut self) -> CorpusKitResult<usize> {
        usize::try_from(u32::from_le_bytes(
            self.take(4)?.try_into().map_err(|_| malformed("invalid frame length"))?,
        )).map_err(|_| malformed("frame length exceeds address space"))
    }

    pub(super) fn count(&mut self, minimum_entry_bytes: usize) -> CorpusKitResult<usize> {
        let count = self.length()?;
        if count > self.remaining.len() / minimum_entry_bytes {
            return Err(malformed("accounting entry count exceeds frame body"));
        }
        Ok(count)
    }

    pub(super) fn int(&mut self) -> CorpusKitResult<i64> {
        Ok(i64::from_le_bytes(
            self.take(8)?.try_into().map_err(|_| malformed("invalid frame counter"))?,
        ))
    }

    pub(super) fn bytes(&mut self) -> CorpusKitResult<&'a [u8]> {
        let length = self.length()?;
        self.take(length)
    }

    pub(super) fn text(&mut self) -> CorpusKitResult<&'a str> {
        std::str::from_utf8(self.bytes()?).map_err(|_| malformed("invalid UTF-8 accounting identity"))
    }

    pub(super) fn finish(self) -> CorpusKitResult<()> {
        if !self.remaining.is_empty() {
            return Err(malformed("trailing accounting frame bytes"));
        }
        Ok(())
    }
}
