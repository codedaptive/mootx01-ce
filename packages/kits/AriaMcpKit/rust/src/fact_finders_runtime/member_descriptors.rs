use super::{arctic_member_files, descriptor, gliclass_member_files};
use fact_extraction_kit::FactFinderMember;
use fact_extraction_kit_providers::FactFinderPackage;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};

pub fn member_descriptors(package: &FactFinderPackage)
    -> Result<Vec<(String, ModelPackageDescriptor)>, RuntimeFailure> {
    let mut descriptors = Vec::new();
    for member in package.members() {
        let files = match member.variant.kind {
            FactFinderMember::Gliclass => gliclass_member_files(
                &member.seed.directory,
                &member.seed.gliclass.as_ref().ok_or(RuntimeFailure::UnsupportedPackage)?.runtime,
            )?,
            FactFinderMember::Arctic => arctic_member_files(&member.seed.directory)?,
        };
        descriptors.push((member.seed.name.clone(), descriptor(&member.seed.directory, &files)?));
    }
    Ok(descriptors)
}
