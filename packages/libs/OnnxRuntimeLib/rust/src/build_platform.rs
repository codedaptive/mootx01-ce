use crate::provider_platform::ProviderPlatform;

pub(crate) fn build_platform() -> ProviderPlatform {
    if cfg!(target_os = "macos") {
        ProviderPlatform::MacOs
    } else if cfg!(target_os = "windows") {
        ProviderPlatform::Windows
    } else {
        ProviderPlatform::Linux
    }
}
