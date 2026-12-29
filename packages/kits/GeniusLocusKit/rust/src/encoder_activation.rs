//! Model-directory resolution for span-encoder activation.
//!
//! The `"encoder"` value of the `embedding_provider` manifest key makes the
//! coordinator build a `SpanEncoder` from the active registry row; the
//! resolver here answers "where are that model's files on this device". The
//! bundling unit supplies the production conformer; `NilModelDirectoryResolver`
//! (the default) answers `None` for every id, which the coordinator treats
//! as "model unavailable" (recall runs lexical-only, one stderr line).

mod bundled_model_directory_resolver;
mod model_directory_resolving;
mod nil_model_directory_resolver;

pub use bundled_model_directory_resolver::BundledModelDirectoryResolver;
pub use model_directory_resolving::ModelDirectoryResolving;
pub use nil_model_directory_resolver::NilModelDirectoryResolver;
