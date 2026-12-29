use std::path::Path;
use model_runtime_kit::{ModelAsset,RuntimeFailure};
use super::process_budget;
use super::receipt_at::receipt_at;

#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) fn receipt_charge(assets:&mut Vec<ModelAsset>,receipt:Option<&Path>)->Result<(i64,i64,Option<i64>),RuntimeFailure> {
    let (asset,measured)=match receipt {Some(path)=>receipt_at(path)?,None=>(None,None)};
    assets.extend(asset);
    let installed=assets.iter().try_fold(0i64,|n,a|n.checked_add(a.bytes)).ok_or(RuntimeFailure::UnsupportedPackage)?;
    let peak=measured.unwrap_or(installed).max(installed);
    if peak>process_budget() {return Err(RuntimeFailure::ResourceDenied);}
    Ok((installed,peak,measured.filter(|m|*m<installed)))
}

#[cfg(test)]
#[path="receipt_charge_tests.rs"]
mod receipt_charge_tests;
