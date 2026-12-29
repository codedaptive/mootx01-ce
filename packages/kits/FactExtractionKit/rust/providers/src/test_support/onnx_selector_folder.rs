use super::onnx_protobuf::{delimited, integer};
use crate::arctic_selector::template_directory_digest;
use crate::onnx_graph::ARCTIC_INPUTS;
use serde_json::{json, Value};
use std::path::Path;

const TEMPLATES: [&str; 2] = ["age", "birthday"];
const VOCAB: &str = "[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\nworld\n";
const RECEIPT: &[u8] = br#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#;
const WEIGHTS: &str = "selector.weights";

pub struct OnnxSelectorFolder {
    pub manifest: Value,
    pub inputs: Vec<String>,
    pub output: String,
    pub shape: Vec<u64>,
    pub constants: Vec<f32>,
    pub model: bool,
}

impl Default for OnnxSelectorFolder {
    fn default() -> Self {
        let manifest = json!({"schema_version":1,"architecture":"arctic-cls-multihead-v1",
            "sequence_lengths":[512], "heads":{
                "categories":{"kind":"multilabel","labels":["age","birthday"]},
                "followup":{"kind":"categorical","labels":["no","yes","maybe"]},
                "variant__birthday":{"kind":"multilabel","labels":["day","month"]}},
            "output":{"name":"logits","width":7,"heads":[
                {"name":"categories","width":2,"columns":[0,2]},
                {"name":"followup","width":3,"columns":[2,5]},
                {"name":"variant__birthday","width":2,"columns":[5,7]}]}});
        Self {
            manifest,
            inputs: ARCTIC_INPUTS.map(String::from).to_vec(),
            output: "logits".into(),
            shape: vec![1, 7],
            constants: vec![1.0, 2.0, 0.0, 1.0, 2.0, 3.0, -3.0],
            model: true,
        }
    }
}

impl OnnxSelectorFolder {
    pub fn write(&self, directory: &Path) -> String {
        let templates = directory.join("templates");
        std::fs::create_dir_all(&templates).unwrap();
        for (bit, name) in TEMPLATES.iter().enumerate() {
            std::fs::write(templates.join(format!("{name}.json")), template(name, bit)).unwrap();
        }
        let digest = template_directory_digest(&templates).unwrap();
        std::fs::write(directory.join("vocab.txt"), VOCAB).unwrap();
        let mut manifest = self.manifest.clone();
        manifest["template_sha256"] = json!(digest);
        std::fs::write(directory.join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        if self.model {
            std::fs::write(directory.join("model.onnx"), self.graph()).unwrap();
            std::fs::write(directory.join(WEIGHTS), 0.0f32.to_le_bytes()).unwrap();
            std::fs::write(directory.join("model.onnx.export-receipt.json"), RECEIPT).unwrap();
        }
        digest
    }

    fn graph(&self) -> Vec<u8> {
        let mut graph = delimited(2, b"selector");
        for (index, input) in self.inputs.iter().enumerate() {
            graph.extend(delimited(11, &value_info(input, &[1, 512])));
            graph.extend(delimited(1, &node("Cast", &[input], &format!("cast{index}"), Some(("to", 1)))));
        }
        graph.extend(delimited(1, &node("Add", &["cast0", "cast1"], "sum01", None)));
        graph.extend(delimited(1, &node("Add", &["cast2", "cast3"], "sum23", None)));
        graph.extend(delimited(1, &node("Add", &["sum01", "sum23"], "sum", None)));
        graph.extend(delimited(1, &node("ReduceSum", &["sum"], "reduced", Some(("keepdims", 0)))));
        graph.extend(delimited(1, &node("Mul", &["reduced", "zero"], "cleared", None)));
        graph.extend(delimited(1, &node("Add", &["cleared", "constants"], "values", None)));
        graph.extend(delimited(1, &node("Cast", &["values"], &self.output, Some(("to", 10)))));
        graph.extend(delimited(5, &external_zero()));
        graph.extend(delimited(5, &tensor("constants", &[1, self.constants.len() as u64], &self.constants)));
        graph.extend(delimited(12, &value_info(&self.output, &self.shape)));
        [integer(1, 8), delimited(8, &integer(2, 11)), delimited(7, &graph)].concat()
    }
}

fn template(name: &str, bit: usize) -> String {
    format!(r#"{{"schema_version":2,"template":"{name}","parent":"Demographics","shape":"factoid","bit":{bit},"fields":["subject","value","qualifier"],"field_types":{{"subject":"string","value":"string","qualifier":"string"}},"required_fields":["subject","value"],"variants":{{}},"slot_map":{{"subject":["subject"],"value":["age"]}},"fixed":{{}},"extras":[],"projection":{{"subject":["subject"],"predicates":[{{"predicate":"other_fact","object":"value"}}]}}}}"#)
}

fn value_info(name: &str, shape: &[u64]) -> Vec<u8> {
    let dimensions: Vec<u8> = shape.iter().flat_map(|d| delimited(1, &integer(1, *d))).collect();
    let tensor_type = [integer(1, 10), delimited(2, &dimensions)].concat();
    [delimited(1, name.as_bytes()), delimited(2, &delimited(1, &tensor_type))].concat()
}

fn node(op: &str, inputs: &[&str], output: &str, attribute: Option<(&str, u64)>) -> Vec<u8> {
    let mut result: Vec<u8> = inputs.iter().flat_map(|v| delimited(1, v.as_bytes())).collect();
    result.extend(delimited(2, output.as_bytes()));
    result.extend(delimited(4, op.as_bytes()));
    if let Some((name, value)) = attribute {
        result.extend(delimited(5, &[delimited(1, name.as_bytes()), integer(3, value), integer(20, 2)].concat()));
    }
    result
}

fn tensor(name: &str, dims: &[u64], values: &[f32]) -> Vec<u8> {
    let mut tensor: Vec<u8> = dims.iter().flat_map(|d| integer(1, *d)).collect();
    tensor.extend(integer(2, 1));
    tensor.extend(delimited(8, name.as_bytes()));
    let data: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    tensor.extend(delimited(9, &data));
    tensor
}

fn external_zero() -> Vec<u8> {
    let mut tensor = [integer(1, 1), integer(2, 1), delimited(8, b"zero")].concat();
    for (key, value) in [("location", WEIGHTS), ("offset", "0"), ("length", "4")] {
        tensor.extend(delimited(13, &[delimited(1, key.as_bytes()), delimited(2, value.as_bytes())].concat()));
    }
    tensor.extend(integer(14, 1));
    tensor
}

#[cfg(test)]
#[path = "onnx_selector_folder_tests.rs"]
mod tests;
