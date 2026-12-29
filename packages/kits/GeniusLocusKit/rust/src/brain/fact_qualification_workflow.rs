//! Optional classification plus the shaped extract-all path. Typed metadata is never discarded.

mod conversation_date;
mod qualification_route;
mod route;
mod shaped_request;
mod source_access;
mod supported_shapes;

pub(crate) use conversation_date::conversation_date;
pub(crate) use qualification_route::QualificationRoute;
pub(crate) use route::route;
pub(crate) use shaped_request::shaped_request;
pub(crate) use source_access::source_access;
pub(crate) use supported_shapes::supported_shapes;

#[cfg(test)]
mod conversation_date_tests;

#[cfg(test)]
mod source_access_tests;
