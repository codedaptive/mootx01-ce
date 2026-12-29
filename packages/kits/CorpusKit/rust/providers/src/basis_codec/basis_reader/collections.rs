use std::collections::HashMap;

use crate::basis_codec::BasisCodecError;

use super::BasisReader;

impl<'a> BasisReader<'a> {
    /// Read an f32 vector (u32 LE count, then each f32).
    pub fn read_f32_array(&mut self) -> Result<Vec<f32>, BasisCodecError> {
        let count = self.read_u32()? as usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.read_f32()?);
        }
        Ok(out)
    }

    /// Read an f32 matrix (u32 LE row count, then each row).
    pub fn read_f32_matrix(&mut self) -> Result<Vec<Vec<f32>>, BasisCodecError> {
        let rows = self.read_u32()? as usize;
        let mut out = Vec::with_capacity(rows);
        for _ in 0..rows {
            out.push(self.read_f32_array()?);
        }
        Ok(out)
    }

    /// Read a `HashMap<String, Vec<f32>>`. Entries were written in sorted
    /// key order but the reconstructed map does not depend on order.
    pub fn read_string_f32_vector_map(
        &mut self,
    ) -> Result<HashMap<String, Vec<f32>>, BasisCodecError> {
        let count = self.read_u32()? as usize;
        let mut out = HashMap::with_capacity(count);
        for _ in 0..count {
            let key = self.read_string()?;
            let vec = self.read_f32_array()?;
            out.insert(key, vec);
        }
        Ok(out)
    }

    /// Read a `HashMap<String, usize>` (term → vocabulary index).
    pub fn read_string_u32_map(&mut self) -> Result<HashMap<String, usize>, BasisCodecError> {
        let count = self.read_u32()? as usize;
        let mut out = HashMap::with_capacity(count);
        for _ in 0..count {
            let key = self.read_string()?;
            let idx = self.read_u32()? as usize;
            out.insert(key, idx);
        }
        Ok(out)
    }

    /// Read a `HashMap<String, f32>` (term → scalar weight).
    pub fn read_string_f32_map(&mut self) -> Result<HashMap<String, f32>, BasisCodecError> {
        let count = self.read_u32()? as usize;
        let mut out = HashMap::with_capacity(count);
        for _ in 0..count {
            let key = self.read_string()?;
            let value = self.read_f32()?;
            out.insert(key, value);
        }
        Ok(out)
    }
}
