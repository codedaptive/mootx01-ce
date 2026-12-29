"""Offline export with the TokenClfDataset v2 input contract.

Model-token IDs come from tokenize/convert_tokens_to_ids, not HF encode's
postprocessor. Framing uses each tokenizer's own special ids (BOS, EOS, PAD):
mbert 101/102/0, xlmr 0/2/1.
"""
import json
import hashlib
import gc
from pathlib import Path

DATASET_ADAPTER = "llmlingua2-tested-tokenclf"
DATASET_ADAPTER_VERSION = "2"
DATASET_SPECIAL_IDS = {"mbert": (101, 102, 0), "xlmr": (0, 2, 1)}


def frame_tested_ids(content_ids, family):
    """BOS + content + EOS with the family's own special ids, cut to 512, right-padded with its PAD id."""
    bos, eos, pad = DATASET_SPECIAL_IDS[family]
    ids = ([bos] + list(content_ids) + [eos])[:512]
    mask = [1] * len(ids)
    missing = 512 - len(ids)
    return ids + [pad] * missing, mask + [0] * missing


def main():
    import torch,onnx,numpy as np,onnxruntime as ort
    from transformers import AutoModelForTokenClassification,AutoTokenizer
    from onnxruntime.quantization import quantize_dynamic,QuantType
    import argparse
    parser=argparse.ArgumentParser(description='Offline LLMLingua-2 fixed512 ONNX export and CPU reference')
    parser.add_argument('--source',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args();source=args.source.resolve();out=args.output.resolve();out.mkdir(parents=True,exist_ok=True)
    torch.set_num_threads(1);torch.set_num_interop_threads(1)
    tokenizer=AutoTokenizer.from_pretrained(source,local_files_only=True);tokenizer.padding_side='right'
    tokenizer.add_special_tokens({'additional_special_tokens':[f'[NEW{i}]' for i in range(100)]})
    model=AutoModelForTokenClassification.from_pretrained(source,local_files_only=True).eval()
    class Export(torch.nn.Module):
     def __init__(self,m):super().__init__();self.m=m
     def forward(self,input_ids,attention_mask,token_type_ids):return self.m(input_ids=input_ids,attention_mask=attention_mask,token_type_ids=token_type_ids).logits
    text='Alice lives in Berlin. 東京の会議は火曜日です。 Bob paid 42 dollars.'
    family='xlmr' if model.config.model_type=='xlm-roberta' else 'mbert'
    ids,mask=frame_tested_ids(tokenizer.convert_tokens_to_ids(tokenizer.tokenize(text)),family)
    inputs={'input_ids':torch.tensor([ids],dtype=torch.long),'attention_mask':torch.tensor([mask],dtype=torch.long),'token_type_ids':torch.zeros((1,512),dtype=torch.long)}
    with torch.no_grad():expected=model(**inputs).logits.numpy()
    torch.onnx.export(Export(model),(inputs['input_ids'],inputs['attention_mask'],inputs['token_type_ids']),str(out/'model.fp32.onnx'),input_names=['input_ids','attention_mask','token_type_ids'],output_names=['logits'],opset_version=17,do_constant_folding=True)
    del model;gc.collect()
    quantize_dynamic(str(out/'model.fp32.onnx'),str(out/'model.onnx'),weight_type=QuantType.QInt8,op_types_to_quantize=['MatMul','Gather'],per_channel=True)
    m=onnx.load(out/'model.onnx');assert any(n.op_type=='MatMulInteger' for n in m.graph.node);assert any(n.op_type=='DynamicQuantizeLinear' for n in m.graph.node)
    for key,value in {'moot.precision':'dynamic-int8-w8a8','moot.dataset_adapter':DATASET_ADAPTER,'moot.dataset_adapter_version':DATASET_ADAPTER_VERSION,'moot.dataset_family':family}.items():
     p=m.metadata_props.add();p.key=key;p.value=value
    onnx.save(m,out/'model.onnx');
    from collections import Counter
    counts=Counter();sizes=Counter()
    for t in m.graph.initializer:
     counts[onnx.TensorProto.DataType.Name(t.data_type)]+=1;sizes[onnx.TensorProto.DataType.Name(t.data_type)]+=len(t.raw_data)
    (out/'quantization-coverage.json').write_text(json.dumps({'initializer_counts':dict(counts),'initializer_raw_bytes':dict(sizes),'operators':dict(Counter(n.op_type for n in m.graph.node))}));del m;gc.collect()
    opts=ort.SessionOptions();opts.intra_op_num_threads=1;opts.inter_op_num_threads=1
    sess=ort.InferenceSession(str(out/'model.onnx'),sess_options=opts,providers=['CPUExecutionProvider']);actual=sess.run(None,{k:v.numpy() for k,v in inputs.items()})[0]
    shift=actual-actual.max(axis=-1,keepdims=True);p=np.exp(shift);p=p/p.sum(axis=-1,keepdims=True)
    (out/'reference.json').write_text(json.dumps({'ids':inputs['input_ids'][0].tolist(),'attention_mask':inputs['attention_mask'][0].tolist(),'scores':p[0,:,1].tolist(),'fp32_logits_max_abs_error':float(abs(expected-actual).max()),'precision':'dynamic-int8-w8a8','dataset_adapter':DATASET_ADAPTER,'dataset_adapter_version':DATASET_ADAPTER_VERSION}))
    assets=[]
    for name in ['model.onnx']:
     path=out/name;h=hashlib.sha256()
     with path.open('rb') as f:
      for b in iter(lambda:f.read(1048576),b''):h.update(b)
     assets.append({'name':name,'path':str(path),'sha256':h.hexdigest(),'bytes':path.stat().st_size})
    (out/'assets.json').write_text(json.dumps(assets));print(json.dumps({'shape':list(actual.shape),'assets':assets,'max_abs_logit_error':float(abs(expected-actual).max())}))


if __name__ == "__main__":
    main()
