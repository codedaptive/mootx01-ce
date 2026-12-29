//! The pooling of each label's scores across windows.
use super::inference_failure;
use model_runtime_kit::RuntimeFailure;

/// Pool each label's evidence across source windows: its maximum score.
pub(crate) fn reduce_window_scores(pooled:&mut[f64],window:&[f64],labels:&[model_runtime_kit::RuntimeLabel],first:bool)->Result<(),RuntimeFailure>{
 if pooled.len()!=window.len()||labels.len()!=window.len()||window.iter().any(|v|!v.is_finite()||!(0.0..=1.0).contains(v)){return Err(inference_failure(format!("window scores invalid: pooled={}, labels={}, scores={window:?}",pooled.len(),labels.len())));}
 for (score,value) in pooled.iter_mut().zip(window){
  if first {*score=*value;}
  else {*score=score.max(*value);}
 }
 Ok(())
}
