use std::{collections::BTreeMap, path::{Path, PathBuf}};

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::{EstateRegistry, OpenEstate},
};
use serving_lib::{JSONRPCError, JSONRPCRequest, JsonValue, ResponsePayload};

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}
pub(crate) use args;

pub fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

pub fn selected_data(result: &serde_json::Value) -> &serde_json::Value {
    let data = &result["structuredContent"]["data"];
    assert!(data.is_object(), "selected-v2 result must carry structured data: {result:?}");
    data
}

pub struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    pub fn new(prefix: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}", std::process::id(), uuid::Uuid::new_v4()
        ));
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&path).expect("scratch directory must be creatable");
        Self { path }
    }

    pub fn join(&self, relative: impl AsRef<Path>) -> PathBuf {
        self.path.join(relative)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub struct SelectedV2Session {
    pub dispatcher: Dispatcher,
    pub default: OpenEstate,
}

impl SelectedV2Session {
    pub fn new(registry: EstateRegistry) -> Self {
        let default = registry.default.clone();
        let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);
        Self { dispatcher, default }
    }

    pub fn call(
        &self,
        name: &str,
        args: &BTreeMap<String, JsonValue>,
    ) -> Result<serde_json::Value, JSONRPCError> {
        let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": serving_lib::to_sj(JsonValue::Object(args.clone())),
            },
        })).unwrap())
        .expect("tools/call request must decode");

        match self.dispatcher.handle(&request).payload {
            ResponsePayload::Result(result) => Ok(serving_lib::to_sj(result)),
            ResponsePayload::Error(error) => Err(error),
        }
    }
}
