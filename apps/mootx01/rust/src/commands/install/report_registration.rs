#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn report_registration(label: &str, outcome: crate::core::service::RegisterOutcome) {
    use crate::core::service::RegisterOutcome::*;
    match outcome {
        Registered(path) => println!("  ✓ {label} service registered ({})", path.display()),
        ManualInstructions(text) => println!("  {text}"),
        SkippedNoBinary(msg) => println!("  skipping {label} service ({msg})"),
        Failed(msg) => eprintln!("  ✗ {label} service: {msg}"),
    }
}
