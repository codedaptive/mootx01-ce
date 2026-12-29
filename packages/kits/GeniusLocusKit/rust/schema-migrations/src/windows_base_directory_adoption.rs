// windows_base_directory_adoption.rs — legacy Windows base directory → catalog
// configuration directory adoption capsule. Rust port only.
//
// Adopts the legacy Windows base directory `%LOCALAPPDATA%\MOOTx01` into the
// catalog's configuration directory `%LOCALAPPDATA%\com.mootx01.ce` (the
// product identity's `APPLICATION_SUPPORT_FOLDER`). The layout INSIDE the base
// is the same in both (`databases\<name>\estate.sqlite`), so no layout capsule
// applies; only the base moved. Without this capsule, the default estate
// resolves to a directory that does not exist, and everything under the legacy
// base is unreachable by every command, including `uninstall --purge` (ruling R4).
//
// Linux needs no adoption: `${XDG_DATA_HOME:-~/.local/share}/mootx01`
// (`UNIX_DATA_FOLDER`) is the catalog's own base directory. macOS is a
// developer-run target for this port and is not adopted.
//
// What the capsule moves: EVERY child of the legacy base, not a named subset.
// The legacy base plays the same role as the configuration directory, so its
// whole content belongs there: the estate root (`databases\`), the LatticeLib
// novel-token pool and the merged `WordClassTable.json` it derives
// (`lattice\`, resolved by `lattice_lib::default_pool_dir` as
// `<configuration>\lattice\pool`), the moot-mgr history store (`moot-mgr\`)
// and the daemon port file. A named subset would silently orphan whatever it
// failed to name.
//
// What the capsule does:
//   1. Reads the old base. Absent or empty means nothing to do — a fresh
//      install, a non-Windows host, or a machine already adopted.
//   2. Refuses when ANY child's destination already exists. Two directories
//      claiming one slot is an operator decision, never a guess; nothing is
//      touched.
//   3. Otherwise renames each child into the new base and removes the emptied
//      old base. Same volume (both live under `%LOCALAPPDATA%`), so each
//      rename is atomic and no bytes are copied.
//
// Resumption needs no move order: each child is one atomic rename of a whole
// subtree, so a run interrupted between renames leaves every child either
// wholly moved or wholly in place, and the next run moves what is left.
//
// This capsule is compiled unconditionally, like geometry normalization and
// unlike the format-step capsules. It is a base-directory concern, not a
// schema concern: the old base can hold an estate of ANY format, so gating it
// on a migration floor would strand the machines furthest behind. It is also
// the reason it runs BEFORE the catalog opens rather than inside the
// migration chain — the chain needs an estate the catalog can already name.
//
// Retirement: when the product's floor rises past every release that could
// have written `%LOCALAPPDATA%\MOOTx01`, delete this module (this file and its
// `windows_base_directory_adoption/` folder), its registration
// in `lib.rs`, its test file `tests/windows_base_directory_adoption_tests.rs` and its
// `mod windows_base_directory_adoption_tests;` line in `tests/main.rs`, and
// `apps/mootx01/rust/src/core/estate_adoption.rs`, the whole file, which is
// the product's only caller. Deleting that file breaks every command that
// calls `adopt_before_catalog_open`, and the compiler names all of them.
// Nothing else in the product knows the old base existed.

mod children;
mod legacy_windows_base_directory;
mod legacy_windows_base_directory_from;
mod legacy_windows_base_folder;
mod run_windows_base_adoption;
mod windows_base_adoption_error;
mod windows_base_adoption_outcome;
mod windows_base_adoption_pending;

pub use legacy_windows_base_directory::legacy_windows_base_directory;
pub use legacy_windows_base_directory_from::legacy_windows_base_directory_from;
pub use legacy_windows_base_folder::LEGACY_WINDOWS_BASE_FOLDER;
pub use run_windows_base_adoption::run_windows_base_adoption;
pub use windows_base_adoption_error::WindowsBaseAdoptionError;
pub use windows_base_adoption_outcome::WindowsBaseAdoptionOutcome;
pub use windows_base_adoption_pending::windows_base_adoption_pending;
