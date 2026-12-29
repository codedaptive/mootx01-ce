use std::path::Path;
use model_runtime_kit::{ModelAsset,RuntimeFailure};
use super::{receipt_charge,short_peak_line};

#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) fn measured_charge(assets:&mut Vec<ModelAsset>,asset:&Path)->Result<(i64,i64),RuntimeFailure> {
    let (installed,peak,short)=receipt_charge(assets,model_runtime_kit::export_receipt::ModelPackageReceipt::path_beside(asset).as_deref())?;
    if let Some(m)=short {
        let package=asset.parent().and_then(|p|p.file_name()).or_else(||asset.file_name()).unwrap_or_default();
        eprintln!("{}",short_peak_line(&package.to_string_lossy(),m,installed));
    }
    Ok((installed,peak))
}
