//! commands/serve/mount_set_inputs.rs — `MountSetInputs`, the plain data the mount-set functions are told about one serve.

/// What `serve_mount_names` and `recorded_mounts_not_applied` are told about one
/// serve. It is plain data: nothing here reads the catalog or the environment, so
/// the mount set can be tested directly.
pub(super) struct MountSetInputs<'a> {
    /// The install catalog's active estate, which is its index zero.
    pub(super) active: &'a str,
    /// The install catalog's `mounted()` list: the active estate first, then the
    /// recorded mounts in mount order.
    pub(super) mounted: &'a [String],
    /// The estate this serve opens.
    pub(super) served: &'a str,
    /// Whether the serve is on the install's active estate: the record `--db` selected
    /// (the active one when `--db` is absent) is the install catalog's active record,
    /// by name or by a path that resolves to its directory (`serves_active_estate`).
    pub(super) serve_is_active: bool,
    /// Whether `--http` was supplied or `MOOTX01_HTTP_PORT` is set to any non-empty value, valid or not.
    pub(super) http: bool,
    /// Whether the serve is frozen (`--frozen`, or MOOTX01_FROZEN=1).
    pub(super) frozen: bool,
    /// Whether `--in-memory` is set.
    pub(super) in_memory: bool,
    /// The normalized registered names of the `--mount` values, in argv order.
    pub(super) argv: &'a [String],
}
