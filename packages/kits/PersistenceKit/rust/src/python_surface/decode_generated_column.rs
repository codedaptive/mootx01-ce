use super::decode_column_type::decode_column_type;
use super::json_fields::JsonFields;
use crate::{GeneratedColumn, GeneratedExpression, StorageResult};
use serde_json::Value;

pub(crate) fn decode_generated_column(value: &Value, path: &str) -> StorageResult<GeneratedColumn> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["name", "type", "expression"])?;
    Ok(GeneratedColumn {
        name: fields.string("name")?,
        column_type: decode_column_type(fields.required("type")?, &fields.key_path("type"))?,
        expression: decode_expression(fields.required("expression")?, &fields.key_path("expression"))?,
    })
}

fn decode_expression(value: &Value, path: &str) -> StorageResult<GeneratedExpression> {
    let fields = JsonFields::object(value, path)?;
    let kind = fields.sole_key()?;
    let at = fields.key_path(kind);
    let inner = fields.required(kind)?;
    let pair = || -> StorageResult<(Box<GeneratedExpression>, Box<GeneratedExpression>)> {
        let (left, right) = operands(inner, &at)?;
        Ok((Box::new(decode_expression(left, &format!("{at}[0]"))?), Box::new(decode_expression(right, &format!("{at}[1]"))?)))
    };
    let shift = || -> StorageResult<(Box<GeneratedExpression>, u8)> {
        let (operand, bits) = operands(inner, &at)?;
        let bits = u8::try_from(JsonFields::integer_of(bits, &format!("{at}[1]"))?)
            .ok()
            .filter(|bits| *bits <= 63)
            .ok_or_else(|| JsonFields::refuse(&format!("{at}[1]"), "expected a shift of 0 to 63"))?;
        Ok((Box::new(decode_expression(operand, &format!("{at}[0]"))?), bits))
    };
    match kind {
        "column" => JsonFields::string_of(inner, &at).map(GeneratedExpression::Column),
        "literal" => JsonFields::integer_of(inner, &at).map(GeneratedExpression::Literal),
        "bit_and" => pair().map(|(left, right)| GeneratedExpression::BitAnd(left, right)),
        "bit_or" => pair().map(|(left, right)| GeneratedExpression::BitOr(left, right)),
        "bit_xor" => pair().map(|(left, right)| GeneratedExpression::BitXor(left, right)),
        "equal" => pair().map(|(left, right)| GeneratedExpression::Equal(left, right)),
        "not_equal" => pair().map(|(left, right)| GeneratedExpression::NotEqual(left, right)),
        "shift_right" => shift().map(|(operand, bits)| GeneratedExpression::ShiftRight(operand, bits)),
        "shift_left" => shift().map(|(operand, bits)| GeneratedExpression::ShiftLeft(operand, bits)),
        other => Err(JsonFields::refuse(path, &format!("unknown expression kind {other:?}"))),
    }
}

fn operands<'v>(value: &'v Value, path: &str) -> StorageResult<(&'v Value, &'v Value)> {
    match value.as_array().map(Vec::as_slice) {
        Some([left, right]) => Ok((left, right)),
        _ => Err(JsonFields::refuse(path, "expected an array of two operands")),
    }
}
