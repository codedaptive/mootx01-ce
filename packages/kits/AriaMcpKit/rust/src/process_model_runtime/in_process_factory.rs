/// The native backends loaded in this process, with no child route: mootai's
/// `product_backend`, and `route_load` with no child for a package no kit's
/// registration matches. After a judge, it asks `backend_registrations()` first
/// (`registered_backend`), so a registered package loads through its kit's
/// loader and nowhere else. A judge whose descriptor fails ModelRuntimeKit's
/// identity check (`validate_identity`) is refused `UnsupportedPackage` before
/// the judge registry is asked. The Tiny is not among them (`UnsupportedPackage`);
/// it loads only through the child. Its loader is in `in_process_factory_load.rs`.
pub(super) struct InProcessFactory;
