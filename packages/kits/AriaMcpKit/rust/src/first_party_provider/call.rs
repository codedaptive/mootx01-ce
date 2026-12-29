//! One admitted provider call, as the operations see it. Its impl is in
//! `call/call_impl.rs`.

mod call_impl;

use crate::community_handler::FirstPartyRecallPolicy;
use crate::v2::render::V2ResultMeta;

use super::session::Session;
use super::ProviderHost;

/// One admitted call, as the operations see it.
pub(super) struct Call<'a> {
    pub(super) host: &'a ProviderHost<'a>,
    pub(super) session: &'a Session,
    pub(super) name: &'a str,
    /// The call's recall policy. A mutation binds the trusted user only at
    /// `NO_GRANT` (`operations::mutation`).
    pub(super) policy: FirstPartyRecallPolicy,
    pub(super) now_millis: i64,
    /// The provider's identity (`build_id` 1.3.0, the provider digest) and
    /// the operation's catalog effect.
    pub(super) meta: V2ResultMeta,
}
