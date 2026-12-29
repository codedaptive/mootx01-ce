use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReceiptParity {
    pub within_bar: Option<bool>,
    pub own_max_abs: Option<f64>,
}

#[derive(Deserialize)]
struct Receipt {
    parity: Option<Parity>,
}

#[derive(Deserialize)]
struct Parity {
    within_bar: Option<bool>,
    own_reference: Option<OwnReference>,
}

#[derive(Deserialize)]
struct OwnReference {
    max_abs: Option<f64>,
}

impl ReceiptParity {
    pub fn parse(bytes: &[u8]) -> serde_json::Result<Self> {
        let parity = serde_json::from_slice::<Receipt>(bytes)?.parity;
        Ok(parity.map_or_else(Self::default, |parity| Self {
            within_bar: parity.within_bar,
            own_max_abs: parity.own_reference.and_then(|own| own.max_abs),
        }))
    }

    pub fn read(directory: &Path) -> Self {
        match std::fs::read(directory.join("package_receipt.json")) {
            Ok(bytes) => Self::parse(&bytes).expect("package receipt parity shape"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => panic!("package receipt: {error}"),
        }
    }

    pub fn from_router_export(bytes: &[u8], member: &str, runtime: &str, bar: f64) -> serde_json::Result<Self> {
        let export: serde_json::Value = serde_json::from_slice(bytes)?;
        let key = format!("{runtime}_vs_lab_max_abs_probability");
        let pointer: String = ["members", member, "runtimes", runtime, &key]
            .iter()
            .map(|segment| format!("/{}", segment.replace('~', "~0").replace('/', "~1")))
            .collect();
        Ok(export.pointer(&pointer).and_then(serde_json::Value::as_f64).map_or_else(Self::default, |gap| Self {
            within_bar: Some(!(gap > bar)),
            own_max_abs: Some(gap),
        }))
    }

    pub fn from_receipt_or_export(
        receipt: Option<&[u8]>,
        export: Option<&[u8]>,
        member: &str,
        runtime: &str,
        bar: f64,
    ) -> serde_json::Result<Self> {
        match (receipt, export) {
            (Some(receipt), _) => Self::parse(receipt),
            (None, Some(export)) => Self::from_router_export(export, member, runtime, bar),
            (None, None) => Ok(Self::default()),
        }
    }

    pub fn read_member(directory: &Path, bar: f64) -> Self {
        let receipt = read_if_present(&directory.join("package_receipt.json"));
        let export = directory.ancestors().nth(3).and_then(|root| read_if_present(&root.join("export.json")));
        let name = |path: Option<&Path>| {
            path.and_then(Path::file_name).map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
        };
        Self::from_receipt_or_export(
            receipt.as_deref(),
            export.as_deref(),
            &name(Some(directory)),
            &name(directory.parent()),
            bar,
        )
        .expect("receipt or router export parity shape")
    }
}

fn read_if_present(path: &Path) -> Option<Vec<u8>> {
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("{}: {error}", path.display()),
    }
}
