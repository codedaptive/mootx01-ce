use std::path::Path;
use serde_json::{Map, Value, json};
use crate::{InstalledModelPackage, PinnedFile, raw_digest};
use super::{lora_adapter_manifest::FILE_NAME, LoraTensor, LORA_MANIFEST_FORM};

pub struct LoraFixture {
    pub base: Value,
    pub adapter: Value,
    pub tensors: Vec<LoraTensor>,
    pub tensor_dtype: String,
}

impl LoraFixture {
    pub fn tiny() -> Self {
        let mut inputs = Vec::new();
        let mut specs = Vec::new();
        let mut tensors = Vec::new();
        for (layer, projection) in [(0, "q_proj"), (0, "v_proj"), (1, "q_proj"), (1, "v_proj")] {
            for (role, suffix, shape) in [("A", "a", [2, 3]), ("B", "b", [4, 2])] {
                let name = format!("layers.{layer}.{projection}.{suffix}");
                inputs.push(json!({"name": name, "layer": layer, "projection": projection, "role": role,
                    "shape": shape, "dtype": "float16"}));
                specs.push(json!({"name": name, "shape": shape, "dtype": "float16"}));
                let bits = vec![0x3C00 + tensors.len() as u16; shape[0] * shape[1]];
                tensors.push(LoraTensor { name, shape: shape.to_vec(), bits });
            }
        }
        let checkpoint = "1".repeat(64);
        Self {
            base: json!({"checkpoint_sha256": checkpoint, "adapter_inputs": inputs}),
            adapter: json!({"form": LORA_MANIFEST_FORM, "adapter_id": "contact-v1", "base_checkpoint_sha256": checkpoint, "rank": 2, "alpha": 4,
                "projections": ["q_proj", "v_proj"], "tensors": specs, "templates": ["contact"]}),
            tensors,
            tensor_dtype: "F16".into(),
        }
    }

    pub fn expected_tensors(bits: [u16; 8]) -> Vec<LoraTensor> {
        let names = ["layers.0.q_proj.a", "layers.0.q_proj.b", "layers.0.v_proj.a", "layers.0.v_proj.b",
            "layers.1.q_proj.a", "layers.1.q_proj.b", "layers.1.v_proj.a", "layers.1.v_proj.b"];
        names.into_iter().zip(bits).map(|(name, bits)| {
            let (shape, count) = if name.ends_with(".a") { (vec![2, 3], 6) } else { (vec![4, 2], 8) };
            LoraTensor { name: name.into(), shape, bits: vec![bits; count] }
        }).collect()
    }

    pub fn write_base(&self, dir: &Path) {
        std::fs::create_dir_all(dir).expect("create the base package directory");
        std::fs::write(dir.join("base-manifest.json"), self.base.to_string()).expect("write the base manifest");
    }

    pub fn write_adapter(&self, dir: &Path) {
        std::fs::create_dir_all(dir).expect("create the adapter package directory");
        std::fs::write(dir.join(FILE_NAME), self.adapter.to_string()).expect("write the adapter manifest");
        std::fs::write(dir.join("adapter.safetensors"), self.tensor_file()).expect("write the tensor file");
        Self::write_install_record(dir, &[FILE_NAME, "adapter.safetensors"]);
    }

    pub fn write_install_record(dir: &Path, files: &[&str]) {
        let files = files.iter().map(|path| {
            let bytes = std::fs::read(dir.join(path)).expect("read a listed file");
            PinnedFile { path: (*path).into(), sha256: raw_digest(&bytes), bytes: bytes.len() as i64 }
        }).collect();
        let record = InstalledModelPackage::new("lora-fixture", "lora", "test", &"a".repeat(64),
            &format!("lora-fixture@{}", "b".repeat(64)), files).expect("a valid install record");
        std::fs::write(dir.join("model-package.json"), record.to_bytes()).expect("write the install record");
    }

    pub fn tensor_file(&self) -> Vec<u8> {
        let mut header = Map::new();
        let mut data: Vec<u8> = Vec::new();
        for tensor in &self.tensors {
            let begin = data.len();
            data.extend(tensor.bits.iter().flat_map(|bits| bits.to_le_bytes()));
            header.insert(tensor.name.clone(), json!({"dtype": self.tensor_dtype, "shape": tensor.shape,
                "data_offsets": [begin, data.len()]}));
        }
        let header = Value::Object(header).to_string();
        let mut file = (header.len() as u64).to_le_bytes().to_vec();
        file.extend(header.as_bytes());
        file.extend(data);
        file
    }
}
