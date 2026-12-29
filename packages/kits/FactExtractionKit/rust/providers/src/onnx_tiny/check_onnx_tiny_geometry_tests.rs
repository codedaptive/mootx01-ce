// codechi:test rit
use super::*;
use ort::tensor::TensorElementType::Int64;

type Graphs = (OnnxGraphDescription, OnnxGraphDescription);

fn tensor(name: &str, element: TensorElementType, shape: &[i64]) -> OnnxTensorDescription {
    OnnxTensorDescription { name: name.to_string(), element: Some(element), shape: shape.to_vec() }
}

fn graphs([p, max, l, kv, d, v]: [i64; 6]) -> Graphs {
    let cache = [l, 1, kv, max, d];
    let outputs = vec![tensor("logits", Float32, &[1, v]), tensor("present_cache_k", Float16, &cache),
        tensor("present_cache_v", Float16, &cache)];
    let prefill = OnnxGraphDescription {
        inputs: vec![tensor("input_ids", Int32, &[1, p]), tensor("attention_mask", Int32, &[1, p]),
            tensor("position", Int32, &[1]), tensor("cache_k", Float16, &cache), tensor("cache_v", Float16, &cache)],
        outputs: outputs.clone(),
    };
    let decode = OnnxGraphDescription {
        inputs: vec![tensor("input_ids", Int32, &[1, 1]), tensor("attention_mask", Int32, &[1, max]),
            tensor("cache_pos", Int32, &[1]), tensor("cache_k", Float16, &cache), tensor("cache_v", Float16, &cache)],
        outputs,
    };
    (prefill, decode)
}

fn edited(sizes: [i64; 6], edit: fn(&mut Graphs)) -> Graphs {
    let mut pair = graphs(sizes);
    edit(&mut pair);
    pair
}

const SMALL: [i64; 6] = [4, 8, 2, 1, 3, 5];

fn geometry([p, max, l, kv, d]: [usize; 5]) -> Result<OnnxTinyGeometry, RuntimeFailure> {
    Ok(OnnxTinyGeometry { prefill_tokens: p, maximum_tokens: max, layers: l, key_value_heads: kv, head_dimension: d })
}

#[test]
fn check_onnx_tiny_geometry_takes_exactly_the_spec_table() {
    let rows: [(&str, Graphs, Result<OnnxTinyGeometry, RuntimeFailure>); 17] = [
        ("small geometry", graphs(SMALL), geometry([4, 8, 2, 1, 3])),
        ("E-v1 geometry", graphs([1024, 2048, 24, 2, 64, 151_936]), geometry([1024, 2048, 24, 2, 64])),
        ("P equal to MAX", graphs([8, 8, 2, 1, 3, 5]), geometry([8, 8, 2, 1, 3])),
        ("inputs in another order", edited(SMALL, |(p, _)| p.inputs.reverse()), geometry([4, 8, 2, 1, 3])),
        ("P past MAX", graphs([9, 8, 2, 1, 3, 5]), Err(RuntimeFailure::AssetMismatch)),
        ("P zero", graphs([0, 8, 2, 1, 3, 5]), Err(RuntimeFailure::AssetMismatch)),
        ("an extra prefill input", edited(SMALL, |(p, _)| p.inputs.push(tensor("extra", Int32, &[1]))),
            Err(RuntimeFailure::AssetMismatch)),
        ("decode named position for cache_pos", edited(SMALL, |(_, d)| d.inputs[2].name = "position".into()),
            Err(RuntimeFailure::AssetMismatch)),
        ("Int64 input ids", edited(SMALL, |(p, _)| p.inputs[0].element = Some(Int64)), Err(RuntimeFailure::AssetMismatch)),
        ("Float16 logits", edited(SMALL, |(_, d)| d.outputs[0].element = Some(Float16)), Err(RuntimeFailure::AssetMismatch)),
        ("a non-tensor cache", edited(SMALL, |(p, _)| p.inputs[4].element = None), Err(RuntimeFailure::AssetMismatch)),
        ("decode present cache of another MAX", edited(SMALL, |(_, d)| d.outputs[2].shape[3] = 16),
            Err(RuntimeFailure::AssetMismatch)),
        ("decode logits of another width", edited(SMALL, |(_, d)| d.outputs[0].shape[1] = 6),
            Err(RuntimeFailure::AssetMismatch)),
        ("a dynamic cache length", edited(SMALL, |(p, d)| for graph in [p, d] {
            for cache in graph.inputs.iter_mut().chain(graph.outputs.iter_mut()).filter(|t| t.shape.len() == 5) { cache.shape[3] = -1; }
            graph.inputs.iter_mut().filter(|t| t.shape == [1, 8]).for_each(|mask| mask.shape[1] = -1);
        }), Err(RuntimeFailure::AssetMismatch)),
        ("a prefill mask of another width", edited(SMALL, |(p, _)| p.inputs[1].shape[1] = 3), Err(RuntimeFailure::AssetMismatch)),
        ("a decode mask of another width", edited(SMALL, |(_, d)| d.inputs[1].shape[1] = 4), Err(RuntimeFailure::AssetMismatch)),
        ("a cache batch of two", edited(SMALL, |(p, d)| for graph in [p, d] {
            for cache in graph.inputs.iter_mut().chain(graph.outputs.iter_mut()).filter(|t| t.shape.len() == 5) { cache.shape[1] = 2; }
        }), Err(RuntimeFailure::AssetMismatch)),
    ];
    for (name, (prefill, decode), expected) in rows {
        assert_eq!(check_onnx_tiny_geometry(&prefill, &decode), expected, "{name}");
    }
}
