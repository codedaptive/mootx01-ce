//! The Swift-declaration table transform.

use crate::complete_content::fences::fence_step;
use crate::complete_content::gated::gated;
use crate::complete_content::lines::{lines, trim};
use crate::complete_content::counter::Counter;
use super::j::J;
use super::table_legend::TABLE_LEGEND;
use super::ending::ending;
use super::fields::fields;
use super::encode::object;
use super::parse::parse;
use super::unpack::unpack;

const DECL_LEGEND:&str="$swiftDeclarations rows follow columns. Original kind and name fields are duplicated in each Swift signature; originalColumns records their original positions. Kind is the declaration keyword; name is its following identifier, or empty for init and non-identifier func names. No declaration text is omitted.\n";

fn declarations_encode(value: &J) -> Option<J> {
    match value {
        J::Array(a) => Some(J::Array(
            a.iter().map(declarations_encode).collect::<Option<_>>()?,
        )),
        J::Object(p) => {
            if value.get("$swiftDeclarations").is_some() {
                return None;
            }
            if p.len() == 1 {
                if let Some(table) = value.get("$packedTable") {
                    let columns = table.get("columns")?.array()?;
                    let rows = table.get("rows")?.array()?;
                    let keys: Vec<_> = columns.iter().map(J::string).collect::<Option<_>>()?;
                    if !rows.is_empty() {
                        if let (Some(k), Some(n), Some(s)) = (
                            keys.iter().position(|x| *x == "kind"),
                            keys.iter().position(|x| *x == "name"),
                            keys.iter().position(|x| *x == "signature"),
                        ) {
                            let matches = rows.iter().all(|row| {
                                let Some(r) = row.array() else {
                                    return false;
                                };
                                if r.len() != keys.len() {
                                    return false;
                                }
                                r[s].string().and_then(fields).is_some_and(|(kind, name)| {
                                    r[k].string() == Some(kind) && r[n].string() == Some(name)
                                })
                            });
                            if matches {
                                let kept: Vec<_> =
                                    (0..keys.len()).filter(|i| *i != k && *i != n).collect();
                                let mut new_rows = Vec::new();
                                for row in rows {
                                    let r = row.array()?;
                                    new_rows.push(J::Array(
                                        kept.iter()
                                            .map(|i| declarations_encode(&r[*i]))
                                            .collect::<Option<_>>()?,
                                    ));
                                }
                                return Some(object(vec![(
                                    "$swiftDeclarations",
                                    object(vec![
                                        (
                                            "columns",
                                            J::Array(
                                                kept.iter().map(|i| columns[*i].clone()).collect(),
                                            ),
                                        ),
                                        ("originalColumns", J::Array(columns.to_vec())),
                                        ("rows", J::Array(new_rows)),
                                    ]),
                                )]));
                            }
                        }
                    }
                }
            }
            Some(J::Object(
                p.iter()
                    .map(|(k, v)| Some((k.clone(), declarations_encode(v)?)))
                    .collect::<Option<_>>()?,
            ))
        }
        _ => Some(value.clone()),
    }
}

pub(in crate::complete_content) fn declarations(source: &str, count: &Counter<'_>) -> String {
    let ls = lines(source);
    let mut fence = None;
    let mut i = 0;
    let mut out = String::new();
    while i < ls.len() {
        let line = ls[i];
        if fence_step(line, 2, &mut fence) {
            out.push_str(line);
            i += 1;
            continue;
        }
        if fence.is_none() && line == TABLE_LEGEND && i + 1 < ls.len() {
            let candidate = parse(trim(ls[i + 1])).and_then(|v| {
                unpack(&v)?;
                let p = declarations_encode(&v)?;
                (p != v).then(|| p.dump())
            });
            if let Some(c) = candidate {
                out.push_str(line);
                out.push_str(DECL_LEGEND);
                out.push_str(&c);
                out.push_str(ending(ls[i + 1]));
                i += 2;
                continue;
            }
        }
        out.push_str(line);
        i += 1;
    }
    gated(source, out, count)
}
