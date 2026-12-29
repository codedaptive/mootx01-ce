use super::{ManifestEntry, KINDS, PORT_RUNTIMES};

pub(super) fn refuse_second_default(packages: &[ManifestEntry]) -> Result<(), String> {
    for kind in KINDS.into_iter().filter(|kind| *kind != "adapter") {
        if packages.iter().filter(|p| p.is_default && p.kind == kind && PORT_RUNTIMES.contains(&p.runtime.as_str())).count() > 1 {
            return Err(format!("models manifest names more than one default {kind} for this port, which takes {}",
                PORT_RUNTIMES.join(" or ")));
        }
    }
    Ok(())
}
