use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;
use super::EstateRecordKind;
use super::EstateSelector;
use super::refuse_flat_layout::refuse_flat_layout;

impl EstateCatalog {
    /// Open the catalog. While a pre-catalog estate's database is still in the
    /// configuration directory this refuses with `MigrationRequired`, whether or
    /// not a catalog file exists, and writes nothing. Otherwise it loads the
    /// catalog file or, when there is none, writes it through `create()` (the
    /// configuration directory and `estatecatalog.json`). A frozen posture uses
    /// `open_frozen()`, which never writes and does not make this refusal.
    /// The one call every command uses to find its estate: `open()?.active()`.
    pub fn open() -> Result<Self, EstateCatalogError> {
        refuse_flat_layout()?;
        if Self::catalog_path().exists() {
            Self::load()
        } else {
            Self::create()
        }
    }

    /// Open the catalog and make `--db <value>` the active estate for this
    /// invocation. The registered records are asked first, through
    /// `registered_record_selecting`: a registered name, or a path whose
    /// canonical `path/name/` is a registered record's directory, selects that
    /// record (S-139), so a registered estate always opens under its registered
    /// posture. Only a path no registered record owns attaches a transient
    /// record at `path/name/`. An unregistered name without a path is refused.
    /// The selection itself writes nothing: it only reorders or adds a record in
    /// the returned in-memory catalog. The `open()` it starts from refuses
    /// a pending pre-catalog estate with `MigrationRequired` and otherwise creates
    /// the catalog file when there is none; `open_frozen_selecting` makes the same
    /// selection and never writes.
    pub fn open_selecting(value: &str) -> Result<Self, EstateCatalogError> {
        Self::open()?.selecting(value)
    }

    /// The read-only open for a frozen posture (S-215): it never writes, in
    /// any case. With a catalog file present it loads it exactly as `open()`
    /// does. With no catalog file it returns the default catalog `create()`
    /// would write (default location `<configuration>/databases`, one
    /// registered record `default` at `<default location>/default`), held in
    /// memory and never saved: no catalog file, no directory. A frozen caller
    /// still refuses a missing estate downstream with its own text.
    pub fn open_frozen() -> Result<Self, EstateCatalogError> {
        if Self::catalog_path().exists() {
            Self::load()
        } else {
            Ok(Self::initial())
        }
    }

    /// The read-only twin of `open_selecting` for a frozen posture: the
    /// catalog `open_frozen()` returns, then the same in-memory selection
    /// `open_selecting` makes (a registered name or a registered record's
    /// directory first, then a transient attach at `path/name/` under the same
    /// manifest and symbolic link checks; an unregistered bare name is
    /// refused). It never writes.
    pub fn open_frozen_selecting(value: &str) -> Result<Self, EstateCatalogError> {
        Self::open_frozen()?.selecting(value)
    }

    /// The selection `open_selecting` and `open_frozen_selecting` share: make
    /// `--db <value>` the active estate of this in-memory catalog. It reads
    /// a transient estate's manifest and checks its files, and writes nothing.
    fn selecting(self, value: &str) -> Result<Self, EstateCatalogError> {
        let mut catalog = self;
        let selector = EstateSelector::parse(value)?;
        // The index of the record the lookup returned: the same element, found
        // by identity, so nothing else in the list can be moved in its place.
        let registered = catalog
            .registered_record_selecting(value)?
            .and_then(|found| catalog.records.iter().position(|r| std::ptr::eq(r, found)));
        if let Some(index) = registered {
            let record = catalog.records.remove(index);
            catalog.records.insert(0, record);
            return Ok(catalog);
        }
        let Some(directory) = selector.directory() else {
            return Err(EstateCatalogError::UnregisteredWithoutPath(value.to_string()));
        };
        let transient = EstateRecord::with(selector.name, directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
        // A manifest left by an earlier run must describe THIS estate, carry
        // no unknown keys, and sit over regular files inside the directory;
        // otherwise the attach is refused before anything opens. A zero-length
        // estate.json is no declaration (`manifest_is_empty`), as for the other
        // catalog readers, so it takes the no-manifest branch. That branch runs
        // verify_files_stay_inside, which also refuses a linked estate
        // directory; read_manifest runs the same check last.
        if transient.manifest_path().exists() && !Self::manifest_is_empty(&transient) {
            Self::read_manifest(&transient)?;
        } else {
            Self::verify_files_stay_inside(&transient)?;
        }
        catalog.records.insert(0, transient);
        Ok(catalog)
    }
}
