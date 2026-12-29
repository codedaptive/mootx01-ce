use crate::frames::swift_serialization_double;

pub(crate) fn proxy_id_number_token(literal: &str) -> String {
    if !literal.contains(['.', 'e', 'E']) {
        return literal.parse::<i64>().map_or_else(|_| literal.to_owned(), |integer| integer.to_string());
    }
    match literal.parse::<f64>() {
        Ok(double) => swift_serialization_double(double),
        Err(_) => literal.to_owned(),
    }
}
