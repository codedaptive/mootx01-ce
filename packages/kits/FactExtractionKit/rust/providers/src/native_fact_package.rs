//! Native package engine selection shared by product factories.
//! Missing engine means the version-1 Tiny package, never NuExtract 2.

mod native_fact_package_impl;
mod native_tiny_fact_package;
#[cfg(test)]
mod tests;

pub use native_fact_package_impl::NativeFactPackage;
pub use native_tiny_fact_package::NativeTinyFactPackage;
