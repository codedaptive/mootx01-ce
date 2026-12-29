use super::try_configure_mootai_child;

pub fn configure_mootai_child_from_settings(config_dir: Option<&std::path::Path>) {
    static UNAVAILABLE_NOTICE: std::sync::Once = std::sync::Once::new();
    if let Err(reason) = try_configure_mootai_child(config_dir) {
        UNAVAILABLE_NOTICE.call_once(|| {
            eprintln!("AriaResident: mootai unavailable ({reason}); the Tiny and the packages a kit's registration matches cannot load");
        });
    }
}
