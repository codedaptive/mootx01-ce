// codechi:test zit
use model_runtime_kit::{
    lora_fixture::LoraFixture, LoraAdapterCache, LoraBaseManifest, ModelPackageDescriptor,
    ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, RuntimeFailure,
    RuntimeHostPolicy,
};
use ort::value::{DynValue, Tensor};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::{Path, PathBuf}, sync::Arc};
use uuid::Uuid;

struct NoFactory;
impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

pub(super) struct Packages(pub PathBuf);

impl Drop for Packages {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Packages {
    pub fn new(fixtures: &Path) -> Self {
        for (file, pin) in [
            ("base/base-manifest.json", "af748886e870a498a192d7c31ac2ea6309ee82ffc3df64238d011f1086dd65d1"),
            ("base/decode.onnx", "b91143de24729e57ca0467311279305a50a2f1dcddb075a36d5a2dbdda3567da"),
            ("base/prefill.onnx", "a539b8e0baccf4d16313af78eb4254cd14d683942845199e79de25f0cfdc113e"),
            ("plain/decode.onnx", "e7b284bc0d9119f47cb04be9e7cb4a29ed19554be106aad2ec04e215fe9c2268"),
            ("plain/prefill.onnx", "607f9ce617f5c994e8dddd975a5b944b478fb95a34b77bb1af8d7959298d3c1c"),
        ] {
            let digest = Sha256::digest(fs::read(fixtures.join(file)).unwrap());
            assert_eq!(format!("{digest:x}"), pin, "{file}");
        }
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        let packages = Self(root);
        fs::create_dir(packages.0.join("base")).unwrap();
        for file in ["base/base-manifest.json", "base/prefill.onnx", "base/decode.onnx"] {
            fs::copy(fixtures.join(file), packages.0.join(file)).unwrap();
        }
        fs::write(packages.0.join("base/export-receipt.json"),
            json!({"schema_version": 1, "measured_peak_bytes": 2500}).to_string()).unwrap();
        packages
    }

    pub fn adapter(&self, id: &str, bits: [[u16; 8]; 8]) {
        let mut fixture = LoraFixture::tiny();
        fixture.adapter["adapter_id"] = json!(id);
        fixture.adapter["rank"] = json!(2);
        fixture.adapter["alpha"] = json!(4);
        for (index, (tensor, values)) in fixture.tensors.iter_mut().zip(bits).enumerate() {
            tensor.shape = if index % 2 == 0 { vec![2, 4] } else { vec![4, 2] };
            fixture.adapter["tensors"][index]["shape"] = json!(tensor.shape);
            tensor.bits = values.to_vec();
        }
        fixture.write_adapter(&self.0.join(id));
    }

    pub fn cache(&self) -> Arc<LoraAdapterCache> {
        let root = self.0.clone();
        let manifest = fs::read(root.join("base/base-manifest.json")).unwrap();
        Arc::new(LoraAdapterCache::new(
            LoraBaseManifest::from_slice(&manifest).unwrap(),
            Arc::new(ModelRuntimeManager::new(1_000_000, RuntimeHostPolicy::Worker, Arc::new(NoFactory), 3_600_000)),
            Box::new(move |id: &str| Some(root.join(id))),
        ))
    }
}

pub(super) fn inputs(decode: bool) -> Vec<(String, DynValue)> {
    let ids = if decode { vec![5_i32] } else { vec![1, 2, 3, 4] };
    let length = if decode { 8 } else { 4 };
    vec![
        ("input_ids".into(), Tensor::from_array(([1, ids.len()], ids)).unwrap().into_dyn()),
        ("attention_mask".into(), Tensor::from_array(([1, length], vec![1_i32; length])).unwrap().into_dyn()),
        (if decode { "cache_pos" } else { "position" }.into(), Tensor::from_array(([1], vec![0_i32])).unwrap().into_dyn()),
    ]
}
