#[cfg(windows)]
pub fn ready_npu_providers() {
    use onnx_runtime_lib::ProviderInstall;
    static READY: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    READY.get_or_init(|| {
        aria_mcp::runtime::configure_onnx_runtime_from_settings(None);
        match onnx_runtime_lib::install_execution_providers() {
            Ok(providers) => for (name, state) in providers {
                let state = match state {
                    ProviderInstall::Ready(_) => continue,
                    ProviderInstall::NotReady => "not ready".to_string(),
                    ProviderInstall::Absent => "absent".to_string(),
                    ProviderInstall::Failed(code) => format!("failed (HRESULT 0x{code:08X})"),
                };
                println!("  NPU provider {name}: {state}");
            },
            Err(error) => println!("  NPU providers: {error}"),
        }
    });
}

#[cfg(not(windows))]
pub fn ready_npu_providers() {}
