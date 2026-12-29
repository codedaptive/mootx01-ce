//! commands/serve/mount_provenance.rs — `mount_provenance`, the applied origin of one mount.

use aria_mcp::runtime::MountProvenance;
use genius_locus_kit::EstateSelector;

/// The applied origin of `name`, keeping the first matching argument's raw spelling
/// and its 1-based position before name-level deduplication or removal of the served
/// estate. Names are normalized by the same selector as `check_mount_name`; a path
/// selector cannot supply a registered-name origin. No matching origin stays `None`.
pub(super) fn mount_provenance(name: &str, applied_recorded: &[String], raw_arguments: &[String]) -> Option<MountProvenance> {
    match (
        applied_recorded.iter().any(|recorded| recorded == name),
        raw_arguments.iter().enumerate().find(|(_, argument)| {
            EstateSelector::parse(argument).is_ok_and(|selector| selector.path.is_none() && selector.name == name)
        }),
    ) {
        (true, Some((index, argument))) => Some(MountProvenance::RecordedAndCommandLine {
            name: name.to_owned(),
            argument: argument.to_owned(),
            position: index + 1,
        }),
        (true, None) => Some(MountProvenance::Recorded { name: name.to_owned() }),
        (false, Some((index, argument))) => Some(MountProvenance::CommandLine {
            argument: argument.to_owned(),
            position: index + 1,
        }),
        (false, None) => None,
    }
}
