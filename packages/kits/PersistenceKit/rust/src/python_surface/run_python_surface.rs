use super::decode_bound_statement::decode_bound_statement;
use super::decode_schema_declaration::decode_schema_declaration;
use super::json_fields::JsonFields;
use super::migrate_store::migrate_store;
use super::open_plaintext_store::open_plaintext_store;
use super::refusal_answer::RefusalAnswer;
use super::transact_store::transact_store;
use serde_json::{json, Value};
use std::io::{Read, Write};

pub fn run_python_surface(input: &mut dyn Read, output: &mut dyn Write) -> i32 {
    let (status, answer) = match answer_request(input) {
        Ok(result) => (0, json!({ "result": result })),
        Err(refusal) => (1, refusal.into_json()),
    };
    match writeln!(output, "{answer}").and_then(|()| output.flush()) {
        Ok(()) => status,
        Err(_) => 1,
    }
}

fn answer_request(input: &mut dyn Read) -> Result<Value, RefusalAnswer> {
    let mut text = String::new();
    input
        .read_to_string(&mut text)
        .map_err(|e| JsonFields::refuse("request", &format!("not readable: {e}")))?;
    let request: Value =
        serde_json::from_str(&text).map_err(|e| JsonFields::refuse("request", &format!("not JSON: {e}")))?;
    let fields = JsonFields::object(&request, "").map_err(|_| JsonFields::refuse("request", "expected an object"))?;
    match fields.string("op")?.as_str() {
        "open" => {
            fields.only(&["op", "path"])?;
            let path = fields.string("path")?;
            open_plaintext_store(&path)?;
            Ok(json!({ "path": path }))
        }
        "migrate" => {
            fields.only(&["op", "path", "schema"])?;
            let path = fields.string("path")?;
            let schema = decode_schema_declaration(fields.required("schema")?, "schema")?;
            migrate_store(&open_plaintext_store(&path)?, &schema)
        }
        "transact" => {
            fields.only(&["op", "path", "statements"])?;
            let path = fields.string("path")?;
            let statements = fields.list("statements", decode_bound_statement)?;
            Ok(transact_store(&open_plaintext_store(&path)?, &statements)?)
        }
        other => Err(JsonFields::refuse("op", &format!("unknown op {other:?}")).into()),
    }
}
