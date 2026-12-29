use genius_locus_kit::estate_format::EstateFormatVersion;

use crate::StampAdmission;

#[derive(Debug)]
pub struct AdmittedEstate {
    pub(crate) admission: StampAdmission,
}

impl AdmittedEstate {
    pub fn format(&self) -> EstateFormatVersion {
        match self.admission {
            StampAdmission::Current => EstateFormatVersion::CURRENT,
            StampAdmission::Historical { found } => found,
        }
    }
}
