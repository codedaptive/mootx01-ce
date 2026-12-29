//! commands/reindex.rs — `mootx01 reindex --lane keyword`: rebuild an estate's
//! keyword (BM25) index in place, then exit (GENIUSLOCUSKIT_SPEC § Keyword-only
//! reindex). Every indexed drawer's keyword document is re-tokenised from its
//! verbatim text plus its ssc_facts supplement
//! (`EstateCoordinator::reindex_keywords`); no drawer is re-imported and no
//! vector is re-encoded, and a second run writes the same documents. It is the
//! repair for an estate whose keyword documents were built without the
//! supplement.
//!
//! An estate stamped below `EstateFormatVersion::CURRENT`, or not stamped at
//! all, is refused before anything opens it for migration, with the
//! `mootx01 upgrade` fix-it: `mootx01 upgrade` is the only migration vehicle, so
//! a reindex must not be the command that rewrites an estate's format. The
//! refusal reads the stamp through a raw handle and leaves the estate file
//! byte-identical. A new (zero-length) database is not read: it has no stamp to
//! refuse. A new or current estate opens through the maintenance path
//! `mootx01 upgrade` uses (the open lays out and stamps a new database, and the
//! migration chain returns at once for a current one; the corpus is wired,
//! nothing is seeded), inside the same resident quiesce: a resident serving this estate keeps the
//! keyword index's RAM mirror, which must not go stale under an outside rewrite,
//! so the resident is stopped for the pass and restarted after it.

mod refuse_historical;
mod run;

pub use run::run;
