//! Unpacking of packed tables back to the JSON they encode.

use super::j::J;

pub(super) fn unpack(value: &J) -> Option<J> {
    match value {
        J::Object(p) => {
            if let Some(table) = value.get("$packedTable") {
                if p.len() != 1 {
                    return None;
                }
                let J::Object(fields) = table else {
                    return None;
                };
                if fields.len() != 2 {
                    return None;
                }
                let columns = table.get("columns")?.array()?;
                let rows = table.get("rows")?.array()?;
                let keys: Vec<_> = columns.iter().map(J::string).collect::<Option<_>>()?;
                if keys.is_empty() || keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k)) {
                    return None;
                }
                let mut out = Vec::new();
                for row in rows {
                    let row = row.array()?;
                    if row.len() != keys.len() {
                        return None;
                    }
                    out.push(J::Object(
                        keys.iter()
                            .zip(row)
                            .map(|(k, v)| Some(((*k).into(), unpack(v)?)))
                            .collect::<Option<_>>()?,
                    ));
                }
                return Some(J::Array(out));
            }
            Some(J::Object(
                p.iter()
                    .map(|(k, v)| Some((k.clone(), unpack(v)?)))
                    .collect::<Option<_>>()?,
            ))
        }
        J::Array(a) => Some(J::Array(a.iter().map(unpack).collect::<Option<_>>()?)),
        _ => Some(value.clone()),
    }
}
