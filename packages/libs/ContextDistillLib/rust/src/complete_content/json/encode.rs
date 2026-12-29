//! Packing of JSON arrays of same-keyed objects into packed tables.

use super::j::J;

pub(super) fn object(p: Vec<(&str, J)>) -> J {
    J::Object(p.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

pub(super) fn encode(value: &J) -> Option<J> {
    match value {
        J::Object(p) => {
            if p.iter().any(|(k, _)| k == "$packedTable") {
                return None;
            }
            Some(J::Object(
                p.iter()
                    .map(|(k, v)| Some((k.clone(), encode(v)?)))
                    .collect::<Option<_>>()?,
            ))
        }
        J::Array(a) => {
            if a.len() >= 3 {
                if let J::Object(first) = &a[0] {
                    let cols: Vec<_> = first.iter().map(|(k, _)| k).collect();
                    if !cols.is_empty()&&a.iter().all(|v|matches!(v,J::Object(p) if p.iter().map(|(k,_)|k).collect::<Vec<_>>()==cols)) {
                if cols.iter().any(|k|*k=="$packedTable"){return None;}
                let mut rows=Vec::new();for v in a {if let J::Object(p)=v {rows.push(J::Array(p.iter().map(|(_,v)|encode(v)).collect::<Option<_>>()?));}}
                return Some(object(vec![("$packedTable",object(vec![("columns",J::Array(cols.into_iter().map(|k|J::String(k.clone())).collect())),("rows",J::Array(rows))]))]));
            }
                }
            }
            Some(J::Array(a.iter().map(encode).collect::<Option<_>>()?))
        }
        _ => Some(value.clone()),
    }
}
