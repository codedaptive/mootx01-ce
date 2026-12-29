use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Write one drawer's subject line. Estate-level pass-through over
    /// `DrawerStore::set_subject_representation`, the seam the filing surface and
    /// the backfill write through. The `mutate` subject path writes through it too.
    pub fn set_subject_representation(
        &self,
        drawer_id: &str,
        subject: &str,
        pipeline_version: &str,
        generated_at: i64,
    ) -> Result<usize, LocusKitError> {
        // The public seam takes four arguments because the GLK coordinator and the
        // subject backfill call it. The custody event those writes seal carries the
        // manifest owner (or "estate") as actor and no note; the backfill has no
        // caller-supplied reason.
        self.store.set_subject_representation(
            drawer_id,
            subject,
            pipeline_version,
            generated_at,
            &self.changed_by_or_estate(),
            None,
        )
    }

    /// Producer-contract regeneration count for live, non-empty-content drawers:
    /// subject absent, or pipeline version NULL or different from the producer.
    /// A NULL version differs from every producer; see `DrawerStore::count_missing_subject`.
    pub fn count_missing_subject(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.store.count_missing_subject(pipeline_version)
    }

    /// Presence debt, NULL-only: the subject-backfill drain lane's `pending`.
    /// See `DrawerStore::count_subject_debt`.
    pub fn count_subject_debt(&self) -> Result<usize, LocusKitError> {
        self.store.count_subject_debt()
    }

    /// The subject-backfill sweep enumerator. See `DrawerStore::subject_debt_batch`.
    pub fn subject_debt_batch(&self, limit: usize) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.subject_debt_batch(limit)
    }

    /// Tier-aware variants. See the `DrawerStore` methods.
    pub fn count_subject_debt_including(&self, pipelines: &[String]) -> Result<usize, LocusKitError> {
        self.store.count_subject_debt_including(pipelines)
    }

    pub fn subject_debt_batch_including(
        &self,
        limit: usize,
        pipelines: &[String],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.subject_debt_batch_including(limit, pipelines)
    }

    /// One producer's debt count: the tier-aware count minus the rows it
    /// refused. See `DrawerStore::count_subject_debt_for_producer`.
    pub fn count_subject_debt_for_producer(&self, pipelines: &[String], refused_by: Option<&str>) -> Result<usize, LocusKitError> {
        self.store.count_subject_debt_for_producer(pipelines, refused_by)
    }

    /// One producer's sweep enumerator: the tier-aware batch minus the rows
    /// it refused. See `DrawerStore::subject_debt_batch_for_producer`.
    pub fn subject_debt_batch_for_producer(&self, limit: usize, pipelines: &[String], refused_by: Option<&str>) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.subject_debt_batch_for_producer(limit, pipelines, refused_by)
    }

    /// Rows `pipeline_version` refused. See `DrawerStore::count_subject_refused`.
    pub fn count_subject_refused(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.store.count_subject_refused(pipeline_version)
    }

    /// Record a producer's refusal on one drawer; the custody event names
    /// the manifest owner (or "estate") as actor. See
    /// `DrawerStore::mark_subject_refused`.
    pub fn mark_subject_refused(&self, drawer_id: &str, pipeline_version: &str, reason: &str, generated_at: i64) -> Result<usize, LocusKitError> {
        self.store.mark_subject_refused(drawer_id, pipeline_version, reason, generated_at, &self.changed_by_or_estate())
    }
}
