use std::{fs::File,io::Read,path::Path};
use sha2::{Digest,Sha256};
use model_runtime_kit::{ModelAsset,RuntimeFailure};

pub(crate) fn file(name:&str,path:&Path)->Result<ModelAsset,RuntimeFailure> {
    if !path.is_absolute() {return Err(RuntimeFailure::AssetMismatch);}
    let mut input=File::open(path).map_err(|_|RuntimeFailure::AssetMismatch)?;
    let mut hash=Sha256::new();let mut count=0i64;let mut buffer=[0u8;1<<20];
    loop {
        let n=input.read(&mut buffer).map_err(|_|RuntimeFailure::AssetMismatch)?;
        if n==0 {break;}
        count=count.checked_add(n as i64).ok_or(RuntimeFailure::AssetMismatch)?;
        hash.update(&buffer[..n]);
    }
    Ok(ModelAsset::new(name,path.display().to_string(),
        hash.finalize().iter().map(|b|format!("{b:02x}")).collect::<String>(),count))
}
