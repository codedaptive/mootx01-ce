use std::path::Path;

pub struct NpyArray {
    pub descr: String,
    pub shape: Vec<usize>,
    pub data: Vec<u8>,
}

impl NpyArray {
    pub fn i32s(&self) -> Result<Vec<i32>, String> {
        self.values("<i4", i32::from_le_bytes)
    }

    pub fn f32s(&self) -> Result<Vec<f32>, String> {
        self.values("<f4", f32::from_le_bytes)
    }

    fn values<T>(&self, descr: &str, read: fn([u8; 4]) -> T) -> Result<Vec<T>, String> {
        let count: usize = self.shape.iter().product();
        if self.descr != descr || self.data.len() != count * 4 {
            return Err(format!("array is {} {:?}, wanted {descr}", self.descr, self.shape));
        }
        Ok(self.data.chunks_exact(4).map(|bytes| read([bytes[0], bytes[1], bytes[2], bytes[3]])).collect())
    }
}

pub fn read_npz(path: &Path) -> Result<Vec<(String, NpyArray)>, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let mut members = Vec::new();
    let mut offset = 0;
    while bytes.get(offset..offset + 4) == Some(b"PK\x03\x04") {
        let header = bytes.get(offset..offset + 30).ok_or("short local header")?;
        let (flags, method) = (u16_at(header, 6), u16_at(header, 8));
        if method != 0 || flags & 8 != 0 {
            return Err(format!("member at {offset} is not stored whole (method {method}, flags {flags})"));
        }
        let (name_length, extra_length) = (usize::from(u16_at(header, 26)), usize::from(u16_at(header, 28)));
        let name_start = offset + 30;
        let extra_start = name_start + name_length;
        let data_start = extra_start + extra_length;
        let name = std::str::from_utf8(bytes.get(name_start..extra_start).ok_or("short name")?)
            .map_err(|_| "member name is not UTF-8")?.to_string();
        let extra = bytes.get(extra_start..data_start).ok_or("short extra field")?;
        let size = stored_size(u32_at(header, 22), u32_at(header, 18), extra)?;
        let data_end = data_start.checked_add(size).ok_or("member size overflows")?;
        let data = bytes.get(data_start..data_end).ok_or_else(|| format!("member {name} is cut short"))?;
        members.push((name.clone(), read_npy(data).map_err(|error| format!("{name}: {error}"))?));
        offset = data_end;
    }
    Ok(members)
}

fn stored_size(uncompressed: u32, compressed: u32, extra: &[u8]) -> Result<usize, String> {
    if compressed != u32::MAX {
        return usize::try_from(compressed).map_err(|_| "member size overflows".to_string());
    }
    let mut field = 0;
    while field + 4 <= extra.len() {
        let (id, length) = (u16_at(extra, field), usize::from(u16_at(extra, field + 2)));
        let body = extra.get(field + 4..field + 4 + length).ok_or("short extra field")?;
        if id == 1 {
            let at = if uncompressed == u32::MAX { 8 } else { 0 };
            let value = body.get(at..at + 8).ok_or("short zip64 field")?;
            let size = u64::from_le_bytes(value.try_into().map_err(|_| "short zip64 field")?);
            return usize::try_from(size).map_err(|_| "member size overflows".to_string());
        }
        field += 4 + length;
    }
    Err("zip64 size field missing".into())
}

fn read_npy(data: &[u8]) -> Result<NpyArray, String> {
    if data.len() < 12 || data.get(..6) != Some(b"\x93NUMPY") {
        return Err("not an npy array".into());
    }
    let (length, start) = match data.get(6) {
        Some(1) => (usize::from(u16_at(data, 8)), 10),
        Some(2 | 3) => (usize::try_from(u32_at(data, 8)).map_err(|_| "header too long")?, 12),
        _ => return Err("unknown npy version".into()),
    };
    let header = std::str::from_utf8(data.get(start..start + length).ok_or("short npy header")?)
        .map_err(|_| "npy header is not text")?;
    if !header.contains("'fortran_order': False") {
        return Err("array is not in C order".into());
    }
    let descr = quoted_after(header, "'descr':").ok_or("npy header has no descr")?;
    let shape = header.split_once("'shape': (").and_then(|(_, rest)| rest.split_once(')')).ok_or("npy header has no shape")?.0;
    let shape = shape.split(',').map(str::trim).filter(|size| !size.is_empty())
        .map(|size| size.parse::<usize>().map_err(|_| format!("bad dimension {size}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(NpyArray { descr: descr.to_string(), shape, data: data[start + length..].to_vec() })
}

fn quoted_after<'a>(header: &'a str, key: &str) -> Option<&'a str> {
    let (_, rest) = header.split_once(key)?;
    let (_, rest) = rest.split_once('\'')?;
    Some(rest.split_once('\'')?.0)
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}
