//! Rules every template-selector package shares, whichever selector it holds
//! (the two finders or the standalone Arctic selector). Swift twin:
//! `SelectorTemplatePackage.swift`.

mod finders_v1_architecture;
mod finders_v1_refusal;
mod gliclass_v1_architecture;
mod gliclass_v1_refusal;
mod installed_template_library;
mod selector_package_architecture;
mod template_identity_format;
mod verified_library;

pub use finders_v1_architecture::FINDERS_V1_ARCHITECTURE;
pub use finders_v1_refusal::FINDERS_V1_REFUSAL;
pub use gliclass_v1_architecture::GLICLASS_V1_ARCHITECTURE;
pub use gliclass_v1_refusal::GLICLASS_V1_REFUSAL;
pub use installed_template_library::installed_template_library;
pub use selector_package_architecture::selector_package_architecture;
pub(crate) use template_identity_format::TEMPLATE_IDENTITY_FORMAT;
pub(crate) use verified_library::verified_library;
