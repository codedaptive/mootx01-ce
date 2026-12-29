// codechi:test zut
use crate::RuntimeFailure;
use super::{read_resident_step_layout, LoraBaseManifest, LoraGraphInput, ResidentStepLayout};

fn base() -> LoraBaseManifest {
    LoraBaseManifest::from_slice(br#"{
        "checkpoint_sha256":"1111111111111111111111111111111111111111111111111111111111111111",
        "adapter_inputs":[
            {"name":"a0","layer":0,"projection":"q","role":"A","shape":[2,3],"dtype":"float16"},
            {"name":"b0","layer":0,"projection":"q","role":"B","shape":[4,2],"dtype":"float16"},
            {"name":"a1","layer":1,"projection":"q","role":"A","shape":[2,3],"dtype":"float16"}
        ]
    }"#).unwrap()
}

fn graph(shape: &[i64]) -> Vec<LoraGraphInput> {
    ["cache_k", "cache_v", "present_cache_k", "present_cache_v"].into_iter()
        .map(|name| LoraGraphInput { name: name.into(), shape: shape.to_vec(), is_float16: true })
        .collect()
}

#[test]
fn reads_resident_step_layout() {
    let mut tensors = graph(&[2, 1, 2, 8, 4]);
    tensors.push(LoraGraphInput { name: "tokens".into(), shape: vec![1, -1], is_float16: false });
    let layout = read_resident_step_layout(&base(), &vec![tensors.clone(); 3], true, Some(&[1, 3])).unwrap();
    assert_eq!(layout, ResidentStepLayout::new(
        vec!["cache_k".into(), "cache_v".into()], vec![2, 1, 2, 8, 4],
        "float16".into(), Some(3),
    ).unwrap());
    assert_eq!(layout.kv_max(), 8);
    tensors.truncate(2);
    assert_eq!(read_resident_step_layout(&base(), &[tensors], false, None),
        Ok(ResidentStepLayout::new(vec!["cache_k".into(), "cache_v".into()],
            vec![2, 1, 2, 8, 4], "float16".into(), None).unwrap()));
}

#[test]
fn refuses_mismatched_resident_step_layout() {
    let base = base();
    let valid = graph(&[2, 1, 2, 8, 4]);
    let missing = |index: usize| {
        let mut tensors = valid.clone();
        tensors.remove(index);
        vec![valid.clone(), tensors]
    };
    let mut wrong_type = valid.clone();
    wrong_type[2].is_float16 = false;
    let mut wrong_value = valid.clone();
    wrong_value[1].shape[2] = 3;
    let mut wrong_present = valid.clone();
    wrong_present[3].shape[4] = 5;
    let other = graph(&[2, 1, 2, 9, 4]);
    let rows = [
        ("no graphs", vec![], None),
        ("missing cache_k", missing(0), None),
        ("missing cache_v", missing(1), None),
        ("missing present_cache_k", missing(2), None),
        ("missing present_cache_v", missing(3), None),
        ("not float16", vec![wrong_type], None),
        ("wrong rank", vec![graph(&[2, 1, 8, 4])], None),
        ("zero dimension", vec![graph(&[2, 0, 2, 8, 4])], None),
        ("dynamic dimension", vec![graph(&[2, 1, 2, -1, 4])], None),
        ("key and value differ", vec![wrong_value], None),
        ("present differs", vec![wrong_present], None),
        ("decode differs", vec![valid.clone(), other.clone()], None),
        ("extend differs", vec![valid.clone(), valid.clone(), other], Some(&[1, 3][..])),
        ("layer count", vec![graph(&[3, 1, 2, 8, 4])], None),
        ("empty extend shape", vec![valid.clone()], Some(&[][..])),
        ("zero extend length", vec![valid.clone()], Some(&[1, 0][..])),
        ("dynamic extend length", vec![valid.clone()], Some(&[1, -1][..])),
    ];
    for (case, graphs, token_shape) in rows {
        assert_eq!(read_resident_step_layout(&base, &graphs, true, token_shape),
            Err(RuntimeFailure::AssetMismatch), "{case}");
    }
}
