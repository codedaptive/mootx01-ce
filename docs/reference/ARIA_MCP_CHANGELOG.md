# ARIA_MCP changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ARIA_MCP_INTERFACE.md on 2026-11-11

### 12.1.0 -- 2026-11-10

agent-a6b5cf1bfdf4a99b4 (AriaMcpKit)

Added: fn new_sqlite_for_maintenance_with_report_at (packages/kits/AriaMcpKit/rust/src/estate_registry.rs).

### 12.0.1 -- 2026-11-09

PATCH (VERSIONING § 3.3), documentation only. § 5.2 `moot_recall_connected`:
with `wing` omitted, the walk follows the whole estate's tunnels, under the same
sensitivity ceiling the one-wing tunnel read applies (S-446). No wire, input,
catalog or digest change.

### 12.0.0 -- 2026-11-03

12.0.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5). It follows 11.1.0. The 10.0.0 entry of 2026-11-01 is the published
10.0.0 and stays as history.

MAJOR class (VERSIONING § 3.3): ruling R-301 redefines an existing requirement,
and a Swift error case is removed. Serve mounts open one by one, each with its
own checks; a mount that fails is reported on stderr and skipped, and the serve
goes on with the default estate and the other mounts. A mount refusal used to
exit with status 1.

§ 2.8: the default estate's open refusal still exits 1; a mount's open refusal
is printed in the new mount skip line and the mount is skipped. New "Mount skip
line" block (S-216, S-223): one format literal per port,
`mootx01 serve: mount '<name>' skipped: <message><action>.`, always ending with
a period; both ports write the literal `mootx01`, not the host's banner. `<name>` is the recorded name or the `--mount` argument with any
connection-string password replaced by `***` (Swift with no provenance: the
lowercase estate UUID). The redaction, one rule in both ports, keeps the text
through its earliest `=` or `://` and appends `***` in place of the rest,
always; text with neither marker, such as a plain catalog name, is unchanged.
Nothing after the first `=` or `://` survives, because every libpq password
follows one; over-masking is accepted (`host=h password=x` becomes `host=***`,
`postgres://u:pw@h/db` becomes `postgres://***`, `/tmp/password=secret` becomes
`/tmp/password=***`). `<action>` is `` ; run `mootx01 db unmount <name>` `` for a recorded
mount and `` ; remove `--mount <name>` from the command `` for a command-line
one (Swift with no provenance: none). A mount recorded in the catalog's mount list and also named by `--mount <argument>` (Rust `RecordedAndCommandLine { name, argument, position }`, Swift `recordedAndCommandLine(name:argument:position:)`, ruling via Orc-Moot #3182) is named by its recorded name, unredacted, and its action is `` ; run `mootx01 db unmount <name>` and remove `--mount #<position> <masked>` from the command ``, the argument masked by the same rule. Both command-line provenances carry the 1-based position of their `--mount` (Rust `position: usize`, Swift `position: Int`, host-supplied and not validated by the kit), and wherever the line shows a `--mount` argument it reads `#<position> <masked>`, so two arguments that mask alike are told apart, ruling Designer #3611, which also accepts the first-marker over-masking as the safe side. Orphaned mounts stay the host's refusal.
The messages: the directory repeat (compared canonical, named as the record
names it, checked first), the new database-file repeat
(`the estate file <mount dir>/estate.sqlite is already served; an estate is
served once`, by the same canonical path or, on Unix, the same device and inode,
either match counting, canonical path only on Windows, no identity for a file
that does not exist yet, checked after the directory and before the open), the open error verbatim with the
coordinator's "already served" refusal, and Swift's
`estate <uuid> is already served; an estate is served once` for both duplicate
reasons. New "Platform log" table: the line is handed unchanged to a reporter
once per skipped mount, never for a fatal refusal (Rust: the one installed with
`install_mount_skip_reporter`, none by default; Swift: `mountSkipReporter`,
defaulting to `Logging.osLog.warning` marked public); the kit redacts no paths.
The three whole-serve refusals stay fatal with their texts.
New "Manifest check before the mount open" block (R-301, Orc-Moot #3763): a Rust
SQLite mount whose `estate.json` the manifest refresh would refuse is refused by
a read-only check with the refresh's rule (`EstateCatalog::read_manifest`; in the
encryption-pending state `EstateOpenPosture::manifest_encryption_of`; nothing
under the frozen posture; an absent manifest is a first run and passes) before
the open creates the directory, the database or an identity key, and is skipped
with the refresh's text (`aria-mcp: estate manifest at <path> could not be read: <error>`
or `... could not be written: <error>`), its directory left as it was.

§ 14.2.1: Swift gains `MountProvenance` (`recorded(name:)`, `commandLine(argument:position:)`, `recordedAndCommandLine(name:argument:position:)`)
and `EstateMount` gains `provenance: MountProvenance?`
(`init(handle:marker:provenance:)`, defaulting to nil); `runResidentDaemon` gains
`mountSkipReporter:` (defaulted, additive); the internal `validateMounts` is
replaced by `admitMounts(_:defaultHandle:frozen:) throws -> MountAdmission` with
`MountAdmission`, `MountSkip` (carrying `provenance`) and `MountSkipReason`;
`EstateHostError.duplicateMount` is removed. The `serve` closure's roster lists
the mounts not skipped. Rust gains `MountProvenance` (`Recorded { name }`,
`CommandLine { argument, position }`, `RecordedAndCommandLine { name, argument, position }`), a required `provenance` field on `EstateMountSpec`
(a struct literal without it no longer compiles), `install_mount_skip_reporter`
and `redact_connection_password`; `validate_mounts` loses its UUID checks and
becomes `validate_mounts(mount_count, http_mode, frozen)`, the posture refusal
only. `run_mounted` checks each mount's directory, then its database file, before
it opens, and no longer checks the estate UUID after the open: the
coordinator's admission refusal is the open's error.

§ 17: every mount now carries its provenance, so the open defect "no unmount
hint on a PostgreSQL mount's skip line" is closed and its row and inline
markers are removed. New open-defect row: a Rust mount refused at admission as a
repeated estate UUID has its `estate.sqlite` changed inside `open_mount` before
the refusal; the fix is GeniusLocusKit's glk-duplicate-id-before-open. New
open-defect row: a Rust mount open that fails after the store is created (the
store open, the estate-UUID read-back, admission and a minted identity key, the
wiring, the refresh's posture recheck or its write) closes the estate but can
leave the files it created, the directory `sqlite_estate_path` creates among
them; the fix is GeniusLocusKit's check-only open (the K-742 `sqlite_file`
classifier, glk-duplicate-id-before-open).

Catalog identity 1108f5e6 unchanged; no tool, schema or JSON-RPC wire change.

Clarifications within 12.0.0: the duplicate-id gate (G2) is open, and the chain
that closes it is stated in the § 17 open-defect row above; the skip line's
reporter (§ 2.8) is a consuming-host obligation (a Warning-level reporter that
applies path redaction), not a kit default. The Swift reporter text states the
same host obligation. The redaction description names Rust's UTF-8 searches;
file-repeat wording covers detected matches, and the G2 observation about other
files is scoped to its copied-default fixture. No requirement is added or
removed by these clarifications.

### 11.1.0 -- 2026-11-02

11.1.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

MINOR class (VERSIONING § 1.2): § 5.2 (`moot_dataset_query`) states the
predicate-operand rule of SPEC § 8.10 (decision S-265): an admitted integer
`val` on a FLOAT column reaches the lower kit as an exact Int64, and an
admitted double stays a float; numeric-string admission in a predicate is not
widened. § 6.1 (`moot_file_dataset`) states the ingestion rule: a nonfinite
numeric string keeps its original text in FLOAT-hinted and unhinted conversion,
CSV inference types a column FLOAT only when every nonempty sampled value
parses finite, and an INT-hinted double converts only within [-2^63, 2^63), so
2^63 remains a float. No tool, schema, wire-format or catalog change; the § 2.3
number grammar and the § 11.9 output text are unchanged; catalog identity
1108f5e6 unchanged.

### 11.0.0 -- 2026-11-01

11.0.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

MAJOR class (VERSIONING § 1.1): § 15.1 records removal of the public Swift
`AriaV2ArgumentDecoder.storageIdentitySpellings` and `matchingStorageIdentity`
functions and the direct LocusKit replacements; § 15.2 records the Rust
mutation authority/lower signatures that carry stored id text. § 3.2 states
the shared id lookup and stored-reference rule in both ports. The
`moot_review_tunnel` Errors entry explicitly includes missing and unreadable
endpoints in its opaque `mutation_unavailable` refusal; no unresolved endpoint
is skipped. No tool, schema or wire-format change; catalog identity 1108f5e6
unchanged.

The `moot_lens_successors` entry states the stored-anchor boundary and the
fixed `lens_unavailable` refusal for a failed anchor-identity read, with
`retryable: false` in both ports. Missing-anchor traversal and existing
argument/admission paths are preserved; the conversion does not remap all
recipe failures. Shared-key lens hydration selects the lexicographically
first admitted stored id when two spellings exist, and fact-successor
projection gates the referenced copy before deduplicating UUIDs.

### 10.0.0 -- 2026-11-01

10.0.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

MAJOR class (VERSIONING § 3.3). Re-books the estate-selection contract recorded
under 9.0.15: the § 2.8 row for `aria-mcp --db <dir>/<name>` selects the registered
estate whose directory that path names, and attaches a transient estate only
for a directory that names no registered estate. This replaces the guarantee
that every path attaches a transient estate, so integrations that require a
transient estate must choose a directory that names no registered estate. The
9.0.15 entry is retained as history; its PATCH classification is superseded by
this MAJOR classification. This version correction introduces no further
behaviour, wire, input, catalog or digest change; catalog identity 1108f5e6
unchanged.

### 9.0.15 -- 2026-10-29

9.0.15 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The § 2.8 reference-server table row for
`aria-mcp --db <dir>/<name>` states the estate selection GeniusLocusKit
performs: the registered estate whose directory that path names, and for any
other path a transient estate attached at that directory, this process only.
The row said every path was a transient estate. The usage line is unchanged.
Documentation of existing behaviour; no wire, input, catalog or digest change;
catalog identity 1108f5e6 unchanged. The 9.0.14 heading's date is corrected to
2026-10-29, the day that change was made.

### 9.0.14 -- 2026-10-29

9.0.14 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The Errors entry of each of the nine ordinary
recalls (`moot_recall_precise`, `_connected`, `_scoped`, `_temporal`, `_shaped`,
`_distilled`, `_vague`, `_walk`, `_composed`) states the lower read failure
refusal: `isError: true`, code `recall_unavailable`, retryable `false`, message
"The requested recall or lens operation is unavailable in the selected estate.",
in both ports, never an empty success, and never used for an argument fault.
Rust now matches Swift and this contract: its text was "Recall is unavailable for
the selected estate." with retryable true; every runner-stage argument check
now comes before the first estate read, as in Swift, so an argument fault on an
estate whose reads fail is still `invalid_argument`: `moot_recall_precise`
(`composition`), `moot_recall_scoped` (an empty `cue`), `moot_recall_temporal`
(`window`, `grab`, `filter`), `moot_recall_shaped` (`preset`, the assisted
presets' `room_id` and `wing_id`, `filter`), `moot_recall_distilled`
(`compression`, `preservation`, `compression_work_limit`, `filter`) and
`moot_recall_walk` (`filter`), the `filter` checks carrying the `start_date` /
`end_date` window; `moot_recall_connected` and `moot_recall_scoped` refuse a
failed read of the rows they display instead of returning fewer rows. No tool,
schema or argument change; catalog identity 1108f5e6 unchanged.

### 9.0.13 -- 2026-10-28

9.0.13 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Version kept in step with ARIA_MCP_SPEC.md 9.0.13,
whose § 11.6 states what a failed stats-store read does. No wire, tool or schema
change; catalog identity 1108f5e6 unchanged. The Rust library gains
`governor_topology_adapter::StatsStoreReadFailureReport` and the `with_reporter`
constructors of `StatsStoreTopologySink` and `StatsStoreMonitoringControl`.
`StatsStoreMonitoringControl.store` is no longer a public field, so a struct
literal no longer builds the control: construct it with
`StatsStoreMonitoringControl::new(store)` (failed reads reported to stderr) or
`StatsStoreMonitoringControl::with_reporter(store, report)`, `store` an
`Arc<observer_sink::StatsStore>`. These types are not listed in this document.

### 9.0.12 -- 2026-10-28

9.0.12 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Document-only: the 9.0.11 entry states the class of
9.0.10 as a fact, and the conditional MINOR sentence is removed from the 9.0.9 entry
(K-754); the class of each is PATCH. No section, behavior, wire, tool or schema
change; catalog identity 1108f5e6 unchanged.

### 9.0.11 -- 2026-10-28

9.0.11 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Document-only: the 9.0.10 entry no longer carries
its conditional MINOR sentence; the class of 9.0.10 is PATCH (K-749). No
section, behavior, wire, tool or schema change; catalog identity 1108f5e6
unchanged.

### 9.0.10 -- 2026-10-28

9.0.10 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). S-206 completes the posture rule of S-203 for
the case S-203 left open. A plaintext request on an absent or zero-byte SQLite
file with something at the sibling `db.key` is refused before anything is
written, with a fourth refusal, P4, whose text is in the § 2.8 table. Such a
request used to proceed, and its `estate.json` then recorded Plaintext over a
keyed file; that open defect is closed and its § 17 row is removed. A request
that was plaintext over a key now gets P4. The manifest refresh, which both
opens share, reruns the posture check immediately before it writes
`estate.json`, above the frozen skip; a mismatch found there (a concurrent
`mootx01 upgrade`, or a `db.key` created after the first check) returns the
matching P1 to P4 refusal and leaves the manifest unwritten.

F2 (Orc-Moot ruling 12:55, Designer) restates the P1 and P3 texts. P1 ends
"if the file is encrypted, request the encrypted posture." P3 says a mount does
not create keys and names `mootx01 db create` as the way the owner creates the
estate and its key. The P2 and P4 texts are unchanged.

S-208 (Designer-Moot, 2026-10-28) settles R-32's encryption-pending state: a
plaintext SQLite file with anything at `db.key` beside it. An encrypted request
and a plaintext request both open it as plaintext, and the host prints R-32's
notice. P2 now refuses an encrypted request on a plaintext SQLite file only when
no `db.key` is beside it, so the 9.0.9 P2 refusal narrows in that state. No open
in that state changes the encryption `estate.json` declares: the refresh keeps
it, rewrites the other fields as for any open, and writes nothing when there is
no `estate.json`.

The class is PATCH because the contract already required the manifest never to
be rewritten to a posture the file does not have, and the refusal enforces it;
the encryption-pending exception rewrites no posture and keeps the declaration
already there. No capability is added. Sections changed: § 2.8 (the P1 and P3
texts, the P2 condition, the P4 row, the admitted and refused cases, the order
sentence, the manifest refresh and recheck), § 14.2.1 (the at-rest posture paragraph: the refusal, the
encryption-pending exception, and a citation of § 2.8 for the four texts and the
admitted cases; the texts are not restated there), § 17 (the open-defect row
removed; the port-divergence row names the encryption-pending exception). Catalog identity 1108f5e6 unchanged; no wire, tool or schema change.

### 9.0.9 -- 2026-10-28

9.0.9 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The Rust serve open and mount open of a SQLite
estate compare the requested at-rest posture (`EstateManifestEncryption`,
plaintext or encrypted) with the estate file before anything else in the arm,
and refuse a contradiction with one of three refusals, P1 to P3, whose texts are
in the § 2.8 table. S-203 is the ruling; it implements the rule of S-172 part 2
that an existing estate's posture is recorded as it is. The § 2.8 prose names
the admitted cases, the posture refusal's order before the format-stamp refusal
(a posture-mismatched file with an older or no stamp gets the posture refusal),
and the manifest consequence. The § 14.2.1 `open_mount` paragraph names the
refusal. `register_sqlite` takes no posture and is not checked. § 17 records two
rows: the Swift divergence, which is not applicable in this kit because the
Swift opens are the host lanes', and one open defect, the plaintext request on an
absent path or a zero-length file with something at the sibling `db.key` path,
which proceeds and whose manifest then records Plaintext over a keyed file.
Sections changed: § 2.8 (three refusal rows
and the at-rest posture paragraphs), § 14.2.1 (`open_mount` paragraph), § 17 (two
rows). The class is PATCH because the contract already required an existing
estate to keep its posture and the refusal enforces it; no capability is added.
Catalog identity 1108f5e6 unchanged; no wire, tool or schema change.

### 9.0.8 -- 2026-10-28

9.0.8 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The § 2.8 refusal table
carries the format-stamp refusal of the Rust SQLite opens (R-287 item 1, S-186
item 5). The serve open,
the mount open and `register_sqlite` refuse an existing non-empty file whose
`glk_estate_format` stamp is absent, older or newer, before geometry normalization,
before the store opens and before any migration write, frozen or not; the refusal is the open's error text, GLK's message after the path
(S-189). The refusal writes no stamp, runs no normalization or migration chain
and records no parked error, so the estate's contents and stamp are unchanged; closing the check's
storage may let SQLite checkpoint WAL frames a writer that exited uncleanly already
committed, which is engine behaviour and not a conversion (S-125 item 3). The frozen missing-file row
covers a zero-byte file too, which is a new estate under the same frozen refusal.
The non-frozen maintenance open (`new_sqlite_for_maintenance*`) admits an
unstamped or older estate and runs the offline migration chain that brings it
current; the chain still refuses a newer stamp or a format it cannot carry. A
frozen maintenance open refuses any non-current stamp with the new refusal text
before geometry normalization, before the store opens and before any migration
write. The Rust open refusals paragraph names the
functions that return the new refusal. § 17 records the Swift divergence as a
port divergence. Rust only in this revision. PATCH is chosen because the
refusal corrects serving of a non-current estate, which the contract already
required to be refused; the wire, tool names, schemas and catalog are unchanged.
Catalog identity 1108f5e6 unchanged.

### 9.0.7 -- 2026-10-25

9.0.7 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Clarifies kit scope and maintenance wording
without changing behavior, product terminology, request-clock requirements,
retired-step history or catalog identities.

### 9.0.6 -- 2026-10-25

9.0.6 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Wording only. Team-role attributions and
branch-workflow references are removed from the prose. Review-round and ruling
citations keep their R-, K- and F- identifiers and their numbered findings and
conditions; historical statements keep their meaning, including the question
under R-159 item 4, which no ruling has resolved and which remains open. No
behavior, contract, input, schema, catalog or digest text changes.

### 9.0.5 -- 2026-10-25

9.0.5 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The Rust port's renderings of a stored Drawer
instant now read it as milliseconds only, as the stored-stamp rule
(ARIA_MCP_SPEC.md § 6.1) and the Swift port already give. Until this release a
stored value whose absolute value was below 1e11 was read as seconds. The
renderings affected were the memory get, list and search rows, the recall,
lens, similar-recall, transcript-recall, contradiction and compact-memory rows,
and the anchored fact source fields `source_filed_at` and `source_event_time`
(§ 2.3). A valid millisecond stamp near the epoch rendered at the wrong instant
(1000 ms as `00:16:40Z`, not `1970-01-01T00:00:01Z`), and a negative stamp near
the epoch was misread the same way. No magnitude test selects a unit any more.
The six output fields of § 2.3 keep their whole-second UTC form, and that
guarantee covers those six fields only.

The caller-input accept set (§ 16.1) is unchanged. No stored record is
converted, and no upgrade step, estate scan or compatibility handling is added.
The disposition of rows written before this change is an operator matter under
ruling R286; this release makes no claim about any estate. BUG K-159 (§ 17) is
unchanged by this release. No input, refusal, catalog, schema, wire or
capability digest change; catalog identity 1108f5e6 and the capability digest
do not move.

### 9.0.4 -- 2026-10-25

9.0.4 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The `moot_propose_contradictions` Output paragraph
describes the success data object in the released catalog shape, with the
cached-expiry rule, and BUG K-677 is removed from that entry and from § 17. Both
ports write `analysis_ref`, `expires_at` and `candidates`; the Swift `results` key
is gone. The Swift change is to success data only: no input, refusal, catalog,
schema or capability digest change, and catalog identity 1108f5e6 is unchanged.
BUG K-360, K-361 and K-362 (§ 17) are not touched by this release.

### 9.0.3 -- 2026-10-25

9.0.3 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

Documentation correction, PATCH class (VERSIONING § 3.3). No behavior, schema,
catalog, capability digest or input changes; catalog identity 1108f5e6 unchanged.

- `moot_fact_timeline` and `moot_fact_search` (ordinary path): the purpose
  and the § 11 item 5 ordering state filing-time ascending, oldest first; the
  `limit` keeps the first rows in that order. The canonical selector branch
  keeps the query page order, stored source ID then fact ID, which is stated
  as its own order rather than filing time.
- `moot_read_journal` and `moot_write_journal`: the purpose names this server's
  own diary under the fixed agent identity `mcp-agent`, in both ports. No input
  is added, and no input selects another agent.
- `moot_propose_contradictions`: the Output paragraph is widened and labelled
  BUG K-677. The earlier text named only `expires_at`; the divergence also covers
  the top-level success key (`results` in Swift, `analysis_ref` and `candidates`
  in Rust) and the catalog output schema. A § 17 row records it. The divergence
  is not closed by this release.
- § 17: the K-181 row escapes the table literal `memory|memories` as
  `memory\|memories`, so the pipe no longer splits the row.

### 9.0.2 -- 2026-10-25

9.0.2 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

Output-instant form, S-86 under K-627. § 2.3 states that the six output instant
fields named there (fact, journal and contradiction rows) are UTC whole seconds,
`YYYY-MM-DDTHH:MM:SSZ`, rounded down from the stored millisecond stamp. Swift already
wrote this form for them; Rust wrote a `.mmm` fraction for a nonzero remainder, and
that fraction is removed. The six fields are named in § 2.3 and in the tool entries
that carry them: fact rows (`event_time`, `sourceContext.sourceTimestamp`, and
`source_filed_at` and `source_event_time` on anchored rows), `moot_read_journal` and
`moot_write_journal` (`written_at`), and `moot_hunt_contradictions` and
`moot_propose_contradictions` (`expires_at`; the Swift propose result does not carry
it, an existing divergence left open here). Field names and shapes do not change.
Stored millisecond stamps and the caller-input accept set (§ 16.1) do not change.
No record is converted: older-version repair belongs only in `mootx01 upgrade`, and
no compatibility handling is added. Catalog identity 1108f5e6 and the capability
digest do not move. BUG K-159 (§ 17) is unchanged by this release.

### 9.0.1 -- 2026-10-25

9.0.1 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

Documentation only: no wire, catalog or behaviour change. K-580 is closed by S-68:
NeuronKit's Rust governor now writes and loads the topology snapshot and its
fingerprint under the uppercase hyphenated estate id, as the Swift governor does.
The open-defect text is removed from § 13.1 and from the § 17 source reconciliation.
A row a Rust host wrote under the lowercase id is not read and is not re-keyed: S-68,
as amended on 2026-10-25, retires the `mootx01 upgrade` re-key step, so that step is not
required and the map re-folds once from the next uppercase snapshot. No read checks both
cases. The 8.2.1 entry stays as history; the open defect it records is closed here.
Catalog identity 1108f5e6 and the capability digest do not move.

### 9.0.0 -- 2026-10-25

9.0.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).
A major version because the documented public recall-authority initializer requires
a new argument: constructing clients must supply their resolved reference-expansion
bounds.

§ 14.3 publishes `AriaV2GeniusLocusRecallLensAuthority.referenceExpansionLimits` and
the required `referenceExpansionLimits:` parameter after `now:` on its initializer.
§ 14.1 and § 14.4 state that the dispatcher's or first-party executor's settings-built
or injected bounds and existing request instant reach CognitionKit's
`DistilledRecall.Input`. § 14.2.1 records the corresponding Rust runner arguments.
The intent-span converter does not read the bounds, so the deterministic reply is
unchanged. No wire, catalog or capability-digest change.

### 8.3.0 -- 2026-10-24

8.3.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

§ 14.1 adds the optional final `referenceExpansionLimits:` parameter to Swift
`ToolDispatcher.init`, its once-at-construction settings load, retention through
`registering(_:)` and `withMonitoringControl(_:)`, and the required limits parameter
on `AriaV2MemoryOperations.init`. § 14.2.1 lists the Rust
`Dispatcher::with_reference_expansion_limits` builder beside `with_estate_hosts`
and names the settings load in `Dispatcher::new`. § 14.4 lists the same optional
construction override for Swift `FirstPartyProviderExecutor`, whose no-argument
construction remains valid. Both `moot_move_memory` first-party wing-fill citations
are re-anchored to the current source. The intent-span render output does not
change with the limits. No wire, catalog or capability-digest change.

### 8.2.1 -- 2026-10-24

8.2.1 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

Documentation only: no wire, catalog or behaviour change. The `GET /api/graph` entry
(§ 13.1) now states the topology snapshot key rule: the snapshot and its fingerprint are
stored and read under the estate id in uppercase hyphenated form, and a row stored under
another case is not read. Spec § 12.2 carries the same rule. The Rust governor's lowercase
write is recorded as open defect `BUG K-580` (§ 13.1, § 17), not as a shipped behaviour.
Catalog identity 1108f5e6 and the capability digest do not move.

### 8.2.0 -- 2026-10-23

8.2.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

db-create-cleanup-parity-2 (AriaMcpKit share, on GeniusLocusKit's R-217 / R-219
surface). The Rust surface gains
`EstateRegistry::register_inmemory_with(&mut self, owner: &str, opening: EstateOpening) -> Uuid`
(§ 14.2.1). It registers an additional in-memory estate under `opening`; with
`EstateOpening::REGISTERED` the estate federates and can issue grants. The estate joins
the registry's estate map (`extras`) but registration does not lift the default-estate
gate: a direct `estate_id` naming it is refused like any foreign `estate_id`. The selected
surface reaches it only by its handle UUID: as the `comparison_estate_id` of
`moot_lens_overlap` and `moot_lens_divergence`, and, when it is the registry's only
additional estate, as the source `moot_federated_recall` reads under a grant it has issued
to the default estate. It replaces `register_inmemory_federating`, a draft that no
document listed and only tests called.
`register_inmemory(owner)`, public and unlisted until now, is listed beside it as the same
call with `EstateOpening::TRANSIENT`. Every registry coordinator now carries an identity
folder, `identity` under the product configuration directory (an in-memory estate ignores
it), so a federating open of a durable estate no longer fails with
`IdentityFolderRequired`: GeniusLocusKit's three-argument `issue_grant` signs with the
estate's own identity, and a durable estate keeps that identity in the folder. Rust only:
Swift has no `EstateRegistry`. No wire or catalog change: the catalog identity 1108f5e6
and the capability digest do not move. The Spec is at 8.2.0 in the same change.

### 8.1.0 -- 2026-10-23

8.1.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).

onnx-runtime-load (R-140 G-1 (a)). The Rust surface gains
`aria_mcp::runtime::configure_onnx_runtime_from_settings(config_dir: Option<&Path>)`
(§ 14.2.1). It records the process's ONNX Runtime library path from
`recall_compression.ort_library`. The serve (`run_mounted`, both transports) and the
one-shot dream runner call it before they open the estate; each estate host calls it
again at launch, after the open and before the learned scorers. It loads nothing. Rust only: Swift has
no twin, because OnnxRuntimeLib is Rust-only. The `aria-mcp` crate takes a direct
dependency on `onnx-runtime-lib`. No wire or catalog change: the catalog identity
1108f5e6 and the capability digest do not move. The Spec is at 8.1.0 in the same change.

### 8.0.0 -- 2026-10-22

8.0.0 is the kit version, shared with ARIA_MCP_SPEC.md (VERSIONING § 5).
A MAJOR version under R-201 rule 3: four shipped public Rust names are
removed: `dataset_tools::DATASET_TOOL_NAMES`,
`dataset_tools::is_dataset_tool`, `dataset_tools::dispatch` and
`tool_list::accepted_arg_keys`. The rulings R-166, R-168, R-178 and R-181 remain:
the operation entries state the live reply text of the original 26-tool set
and the echo-query behaviour of three ordinary recalls. One shared fixture
pins the cases described below, with the coverage limits stated there, and
both ports read it; the open divergences and grammars are labelled in § 17.
No catalog change; catalog identity `1108f5e6` unchanged.

Argument checks (R-166 items 1 and 2, D1). A fault the shared argument decoder
rejects is a JSON-RPC `-32602` error. A check that runs after decode is an
`isError: true` result with code `invalid_argument`, not retryable. Where an operation's Errors
entry states a refusal's stage, the stage is the one the source gives. The
`moot_file_fact` subject refusal is decode-stage in both ports; its `isError`
form is `BUG K-179`, held in § 17. A foreign `estate_id` on one of the
23 lenses (§ 8) is `isError: true`, code `lens_unavailable`, not retryable, with
the text of ARIA_MCP_SPEC.md § 7.3, in both ports; that is the one exception to
`invalid_argument`. A foreign `estate_id` on the nine ordinary recalls, on
`moot_memory_search`, `moot_memory_get`, `moot_file_memory`, `moot_memory_list`,
`moot_hunt_contradictions` and `moot_propose_contradictions` is `isError: true`,
code `invalid_argument`, not retryable, with the same text, in both ports (K-302;
K-303 and K-304 for the last three, R-238 item 1). On the last three the check runs
first after decode, except that on `moot_propose_contradictions` it runs before the
analysis-reference lookup. The list's `inventory_unavailable` refusal (provider
failure, mismatched snapshot, revalidation) keeps its code and text (R-238 item 2).
Before this change, Rust's common foreign-estate guard and `moot_memory_search`
refused with `estate_unavailable`. Rust now refuses the 23 lenses with
`lens_unavailable`, and the nine ordinary recalls and the three memory tools with
`invalid_argument`, as Swift does.

Subject contract (R-166 items 3 and 4). The subject contract is 120 grapheme
clusters, the unit both ports count. `moot_file_memory` refuses at decode, as a
`-32602` error at `$.subject`: an empty subject, after trimming, and an oversize
subject, each with `exceeds the subject length contract` and the correction
`provide at most 120 grapheme clusters`; a missing subject with
`Missing required argument 'subject'.`. The length text names no count, so a
caller compresses the subject and retries. R-166 item 3 (ruled 2026-10-05) is
the contract. An empty subject now gets the same refusal as an oversize one, in
both ports (K-307); the held § 17 row for that mismatch is deleted.
`moot_file_fact` trims the subject, counts grapheme clusters, and refuses an
empty or oversize subject at decode, as a `-32602` error at `$.subject` with the
text `Argument 'subject' must contain 1–120 characters.`, in both ports. The
`isError` form of that refusal (an `invalid_argument` result, not retryable),
which R-166 item 4 specifies, is `BUG K-179`: an open contract mismatch, held
(§ 17); this pair claims no fix for it. K-308 relabels its § 17 row to that id.
`moot_update_memory` (`mutation=set_subject`) is not on this path: it trims the
value first, then checks the emptiness and the 120-cluster bound on the trimmed
value, in both ports (R-238 item 5), and stores the trimmed value. The § 8.3
count clause is dropped (R-238 item 4); no subject refusal reports a count.

Live reply text (R-168, R-178; R-181). The shared fixture
`Tests/Conformance/aria_v2_live_reply_text_parity.json` remains version 1 and
contains 65 cases across 29 tools: the original 50 cases for 26 tools plus
15 echo-query cases for `moot_recall_distilled`, `moot_recall_vague` and
`moot_recall_walk`. Both ports compare the complete `content[0].text` string
with the fixture, including every line, not just its opening line. The fixture
is not a golden for the complete structured result.

The original 50 cases have mixed routes, not uniform admission/egress coverage.
In Swift, 31 call production services with fake lower backends/providers,
three vault-job cases call the production authority with a real in-memory job
registry, and 16 call `ToolDispatcher.dispatch` directly. In Rust, 36 run
through live `tools/call`, eight memory-get cases call the production runner
with a fake memory service, and three vault-job cases and three orchestration
cases call the private formatter/renderer directly (`rust/src/surface.rs`,
module `live_reply_text_parity_private_tests`); the orchestration cases use
a hard-coded estate id. The synchronous Rust vault ledger cannot produce
running or failed vault jobs.

The 15 added echo cases run through live `tools/call` in both ports, with five
variants per recall: absent, false, true, mixed CR/LF/CRLF, and surrounding
whitespace. They pin the complete first text item, including the echo line and
any savings or hint lines, on empty in-memory estates. Separate paired tests
(`Tests/AriaMCPTests/EchoQueryTests.swift`, `rust/tests/echo_query_tests.rs`)
compare the complete result values for false versus absent; for true, they
check line 2, restore the default text by removing that line, and compare the
complete result with the default, including `structuredContent` and its text
mirror. These are within-port result-value comparisons, not shared structured
result goldens or serialized transport-envelope checks. The echo cases do not
exercise populated recalls or the transport loops.

Each of the original 26 tools states its live reply text, with its enumerated
branch variants, in its operation entry. The original 26 are the eleven data-mobility
tools (`moot_reindex`, `moot_palace_import`, `moot_json_import`,
`moot_file_dataset`, `moot_dataset_query`, `moot_dataset_stats`,
`moot_vault_status`, `moot_vault_reconcile`, `moot_vault_import`,
`moot_vault_export`, `moot_vault_job`); `moot_memory_list` and
`moot_memory_get`; the nine knowledge and journal operations (`moot_file_fact`,
`moot_fact_search`, `moot_retire_fact`, `moot_review_fact`,
`moot_fact_timeline`, `moot_connection_search`, `moot_connection_map`,
`moot_write_journal`, `moot_read_journal`); and the four orchestration tools
(`moot_synthesize`, `moot_migration_run`, `moot_migration_confirm`,
`moot_federated_recall`). `moot_file_memory` is outside the set: its
`filed memory <uuid>` opening line is production source only, and no fixture
case pins it. The maintenance receipt of the mobility tools pins the
disabled-LSA text only (` Wing LSA is disabled.`); the enabled-LSA text is not
exercised, and no seam reaches it.

Memory get refusal. When no authorized memory
matches, `moot_memory_get` returns `isError: true`, code `memory_not_found`, not
retryable, with the text `No authorized memory matched the requested reference.`
in both ports. The shared fixture pins this at the subject, distilled and full
depths; no fixture case pins it at skim depth. R-178 ruling 1 names
`moot_memory_get` for its short success texts and does not cover this refusal.

Foreign estate on the memory tools and the three contradiction and list operations
(K-302; K-303, K-304, R-238 item 1). `moot_memory_search`, `moot_memory_get`,
`moot_file_memory`, `moot_memory_list`, `moot_hunt_contradictions` and
`moot_propose_contradictions` refuse an `estate_id` naming another estate with
`isError: true`, code `invalid_argument`, not retryable, and the text `The requested
estate is not available to this caller.`, in both ports. On the three memory tools
the check runs before any other refusal the runner makes, the sensitivity floor
included; on `moot_memory_list` and `moot_hunt_contradictions` it runs first after
decode, and on `moot_propose_contradictions` before the analysis-reference lookup.
Rust's `moot_memory_get` now refuses as Swift does, the § 17 row for that mismatch
is deleted, and the Errors entries of the six operations name the refusal. The
shared refusal fixture pins the three foreign-estate cases of `moot_memory_list`,
`moot_hunt_contradictions` and `moot_propose_contradictions` (R-238 item 3), and each
port has one paired test per operation: Swift `AriaV2MemoryListTests`
`memoryListForeignEstateIsInvalidArgument`, `AriaV2ContradictionsTests`
`huntContradictionsForeignEstateIsInvalidArgument` and
`proposeContradictionsForeignEstateIsInvalidArgument`; Rust
`rust/tests/surface_selection_tests.rs` `memory_list_foreign_estate_is_invalid_argument`,
`hunt_contradictions_foreign_estate_is_invalid_argument` and
`propose_contradictions_foreign_estate_is_invalid_argument`.

Dataset value text and keys (R-166 item 5, R-168 item 3(b), § 11.9). The JSON
reply and the companion CSV write one value text: a whole float keeps `.0`, an
exponent float reads `1e+16`, a uuid is lowercase and hyphenated, a timestamp is
whole seconds ending `Z`, and a blob, json, hlc, fingerprint or array cell is
the string `<blob>`, `<json>`, `<hlc>`, `<fingerprint>` or `<array>` in the JSON
reply and an empty field in CSV. The S6 pin covers booleans, integers, bitmaps,
floats and text only. The shared dataset value text fixture,
`Tests/Conformance/dataset_value_text_parity.json`, pins those cases. The
CSV parsing and import side is not covered by this pair. `moot_dataset_query`
and `moot_dataset_stats` cite the catalog output schema for their data keys, not
§ 11.10. The promised `mean` and `stddev` are absent from the stats output; the
promise stays in the text and is labelled BUG K-162.

Labels (R-166 item 9, R-178). `BUG K-160` labels the 38-digit parser limit, as a
label only. `BUG K-162` labels the S6 tabular grammar and the dataset query and
stats aggregates. `BUG K-181` labels S1, `BUG K-182` S2 and S3, `BUG K-183` S4
with its cap line and fact coaching, `BUG K-184` S5 with connection coaching,
`BUG K-185` the control lines of § 11.3, `BUG K-186` the synthesis document of
§ 11.4, and `BUG K-187` the sensitivity advisory, a separate feature not built.
`BUG K-179` labels the `moot_file_fact` `isError` form (§ 6.3, § 16.1), which
R-166 item 4 specifies and neither port produces.
Each label has one § 17 row, and the entries it affects carry an inline marker. The § 11.3 low line is the
R-178 ruling 3 text, checked against both ports. § 11.3 and the K-185 row state
that no live reply writes the `temporal:` line and that the `walk:`, `note:` and
`hint:` lines are not verified as live. The coaching triggers match headers that
no live reply writes, so the hints do not fire (K-183, K-184). No fix is made
and no spec text is removed.

Closures. K-180 is closed: both ports read the original 50 live reply text
cases across 26 tools, now part of the 65-case, 29-tool shared fixture, and the
Rust `vault_lifecycle_text` has one arm (R-168 item 3(a)). Both ports read the
shared dataset value text fixture, which pins the
retained JSON-reply and companion-CSV cases (R-166 item 5), but K-159 stays
open: its defect is the timestamp calendar/range difference. For
`-62135596800000` ms, Swift's Foundation `ISO8601DateFormatter` prints
`0001-01-03T00:00:00Z`, while Rust's `result_composer::iso8601_utc` prints
`0001-01-01T00:00:00Z`. The calendar/range policy is pending under F3; neither
value is ruled as the expected value. The five ancient/extreme diagnostic
dates are not added to the shared fixture, because a shared expected value
would encode one F3 option before that ruling. The affected query, stats and
vault-export entries carry inline markers, with one K-159 row in § 17.

Echo query (R-181, K-193). `echo_query` is built in both ports on
`moot_recall_distilled`, `moot_recall_vague` and `moot_recall_walk`, an optional
boolean with default false. Absent or false gives the default reply, unchanged.
With it true the text reply gains one line after its first line, `query: `
followed by the query the recall ran with (distilled and walk: the query as sent;
vague: the query after the recall's whitespace trim), and each CR, LF or CRLF in
it becomes one space. Every other line and the structured result are unchanged.
The three operation entries state the line. Before this change the key was
decoded by no production code and had no behaviour.

Public API. No public signature is added by this change, and the Swift port
changes no public symbol. Four public Rust items are removed:
`dataset_tools::DATASET_TOOL_NAMES`, `dataset_tools::is_dataset_tool`,
`dataset_tools::dispatch` and `tool_list::accepted_arg_keys`. The Rust public
error enums `V2RecallLensError` and `V2PreciseRecallFailure` keep their base
variant sets.

### 7.0.0 -- 2026-10-21

7.0.0 is the kit version, shared with ARIA_MCP_SPEC.md. A MAJOR version
(VERSIONING.md §1.1), per ruling R-201 of 2026-10-21: both Rust
re-exports shipped, so a consumer that imports them must change its
code. § 15.2 no longer names `aria_mcp::INSTALL_KEY_FILE` or
`aria_mcp::estate_migration`: the Rust crate dropped both re-exports. Consumers
use `persistence_kit::INSTALL_KEY_FILE` and `persistence_kit::estate_migration`
(mootx01 had already moved to them) (K-225).

### 6.2.2 -- 2026-10-21

6.2.2 is the kit version, shared with ARIA_MCP_SPEC.md. A patch version
(VERSIONING.md §3.3): a clarification, no catalog, schema, digest or wire-shape
change. § 4.2, the `memory` paragraph: a present `estateID` that is not a JSON
string (number, boolean, object, array or `null`) is refused with the shared
resolver's `-32602` error, message `estateID must be a UUID string; omit it to use
the default estate`, no `data` member, before any UUID parse or estate lookup.
Swift now matches Rust's existing resolver text. The `memory` tool stays outside the v2
selected catalog. The adapter's own wrong-type
errors for the other arguments keep the shared decoder shape (`error.data`).

### 6.2.1 -- 2026-10-21

6.2.1 is the kit version, shared with ARIA_MCP_SPEC.md. A patch version
(VERSIONING.md §3.3): § 15.2 names the two Rust re-exports `INSTALL_KEY_FILE`
and `estate_migration`, which the code has carried since 2026-07-25 and
`mootx01` consumes (K-156). No wire, catalog or behaviour change.

### 6.2.0 -- 2026-10-20

6.2.0 is the kit version, shared with ARIA_MCP_SPEC.md. A minor version (rule
R-159): the `memory` adapter's two ports are made the same on every recorded
divergence; the change restores SPEC § 7.1, § 7.2 and § 7.3 and adds contract
text; no public name is removed or renamed.

§ 4.2, the `memory` paragraph. `estateID`: both ports resolve it once per call
through the shared estate resolver, and one naming another estate is refused
with that resolver's `-32602` error object, nothing read or written; the known
divergence note is removed. Refusals: a storage failure while reading the wing,
filing or withdrawing is an `isError: true` result with one of three fixed texts
(`Error: storage failure while reading the memories wing`,
`Error: storage failure while filing <path>`,
`Error: storage failure while withdrawing <path>`), added to the refusal table,
with the underlying error on stderr only; the JSON-RPC `-32603` statement is
removed, and "Withdraws and failures" and the not-atomic paragraph say the
caller sees the `isError` text. Path rule: the two port columns become one
message column with a correction column, and every failure carries the shared
argument-decoder data (`code` `invalid_argument`, `path` `$.<argument>`); the
known divergence note is removed. New: the wrong-type rule (the eight string
and integer arguments, `null` included, are `-32602` in the shared decoder
shape; an absent argument keeps its refusal text and an absent `new_str` means
`""`); the check order; the text rule (Unicode scalars, UTF-8 byte for byte, no
normalization, lines split on U+000A exactly); and the insert rule (exactly one
trailing U+000A stripped, range `[0, <line count>]`). The `view_range` line
split now cites the text rule.

Rule R-162, which amends R-159 and rides in this version. § 4.2: a `create`
with `file_text` `""` and a `str_replace` whose result is `""` are refused with
`Error: File content cannot be empty`, nothing written, checked at the size
cap's point in the order; the refusal table gains that row beside the size-cap
row, and a new "Empty content" paragraph states the rule. The insert rule's
first example is content `"\n"`.

Read under R-159 item 4 (no ruling states it; the question is open), a whole-valued JSON number
is an integer for `insert_line` (`1.0` is `1`; `1.5` and `"1"` stay refused),
as the Rust port already read it. The shared resolver's refusal of an
`estateID` naming another estate, which every direct tool returns, now names
`moot_federated_recall` for grant-authorized cross-estate reads, in both ports
(it named `moot_federated_search`, which is not a catalog operation, as
recorded in R-162's findings). Under R-159 item 10, the frozen `--in-memory`
port divergence (§ 2.8 and § 17) is labelled `BUG K-108`.

Correction to the 6.1.0 entry: it listed the storage failure as an internal
error (`-32603`) under rule R-143, which says nothing about storage failures.
That case had no ruling; R-159 decides it, as above.

The `memory` tool is outside the v2 selected catalog; no catalog or schema
change, and the catalog identity (1108f5e6) is unchanged.

### 6.1.1 -- 2026-10-20

6.1.1 is the kit version, shared with ARIA_MCP_SPEC.md. A patch version: the
`memory` adapter's wire is unchanged in both ports.

§ 4.2, the `memory` paragraph. The Rust port now prints a negative
`insert_line` as the signed value (`-1`), the same text as Swift, so the
known port divergence in that refusal message, recorded in 6.1.0, is closed:
every runner refusal text is the same in both ports, and the note under the
refusal table is removed. "Withdraws and failures" now states that every write
(`create`, `str_replace`, `insert`, `rename`) files its drawer through the
regular write mode in both ports, so a memory-tool drawer is ingested into the
corpus and `moot_memory_search` finds it once the estate's ingest drain has run;
the Rust port now files these writes as Swift does. The `estateID`
divergence stands.

The `memory` tool is outside the v2 selected catalog; no catalog or schema
change, and the catalog identity (1108f5e6) is unchanged.

### 6.1.0 -- 2026-10-20

6.1.0 is the kit version, shared with ARIA_MCP_SPEC.md. A minor version: the
change adds contract text for the opt-in `memory` adapter and takes nothing
away, and a client that follows Anthropic's memory_20250818 contract needs no
change.

§ 4.2, the `memory` paragraph, now states in both ports: the visibility rule
(not tombstoned, raw lifecycle states 0 to 3, adjective sensitivity `normal` or
`elevated`; a superseded drawer and every other state hidden); the argument
table per command, with `new_str` absent meaning `""`; rule R-143, every runner
refusal `isError: true` with its text, the full refusal list included, and
successes `isError: false`; the 102,400-byte cap on the resulting content of
`create`, `str_replace` and `insert`, with the text `Error: File content exceeds
maximum size of 102400 bytes` in both ports and nothing stored on a refusal;
the path rule, which now also refuses a path that is not `/memories` or under
`/memories/` and any hidden (leading-dot) segment, as invalid params (`-32602`)
with each port's message; the `view_range` forms, the refusal of a
non-integer bound, the slice rule and the schema (`string` or a two-integer
array); the 999,999-line limit; the withdraw reasons as they stand; a storage
failure while reading the wing, filing or withdrawing as an internal error
(`-32603`); the two known port divergences (`estateID`, and the printed value of
a negative `insert_line`); and the note that the commands are not atomic. The
citation "§ 4.2 visibility", which named no heading of § 4.2, now points at the
visibility rule in this entry and SPEC § 12.4. The text states the contract the
code holds after this change; the memory tool's edits still file a new drawer and
withdraw the old one.

The `memory` tool is outside the v2 selected catalog; no catalog change, and the
catalog identity (1108f5e6) is unchanged.

### 6.0.2 -- 2026-10-20

6.0.2 is the kit version, shared with ARIA_MCP_SPEC.md.

Both ports now hand the dispatch instant to every request-path recipe this kit
calls (rule R-139). Swift: `WalkRecall` (`moot_recall_walk`) takes the request
`now` the selected recall authority carries, instead of reading the wall clock.
Rust: the `V2OrchestrationProvider` methods `synthesize`, `run_migration`,
`confirm_migration` and `federated_search` each take the dispatch instant as a
last parameter, `now_millis: i64` (Unix epoch milliseconds), so
`moot_synthesize`, `moot_migration_run`, `moot_migration_confirm` and
`moot_federated_recall` read the dispatch instant, not the wall clock, in Rust as
in Swift.

ARIA_MCP_INTERFACE.md § 14.3 and § 15.2 now list the public surface this
touches: the Swift `AriaV2GeniusLocusRecallLensAuthority.init(kit:handle:authorizationFilter:now:)`,
whose `now` (the request instant) is required; the Rust
`aria_mcp::v2::dream::mint_session_id() -> String`, which mints the `moot_dream`
session id, a fresh lowercase hyphenated 8-4-4-4-12 UUID per call (R-149); and
the Rust `V2OrchestrationProvider` trait with its `now_millis` parameter.

6.0.0 entry corrected: it said the dispatch `now` reaches `Bias.run`,
`GroundedSynthesis.Input`, `ShapedRecall.Input` and `runAssisted`. On the
`ShapedRecall` signal path and on `runAssisted` the `now` is accepted and never
read, so it reaches neither in any observable way; `ShapedRecall` reads it only
on its `session_hybrid` preset, where NeuronKit stamps recall telemetry. It
reaches `GroundedSynthesis`, `Bias.run` and, from 6.0.2, `WalkRecall`; in Rust it
reached `GroundedSynthesis` only from 6.0.2, when the orchestration provider took
`now_millis`. The 6.0.0 text is amended in place to say this and points here.

No wire, schema or catalog change; the catalog identity (1108f5e6) is unchanged.

### 6.0.1 -- 2026-10-20

References to the archived proposal no longer name a private file; no behaviour or contract change.

### 6.0.0 -- 2026-10-19

6.0.0 is the kit version, shared with ARIA_MCP_SPEC.md.

Why this is a major: the 5.55.0 change to the `serve` parameter of
`AriaResident.runResidentDaemon` is breaking for any caller that passed a
closure with no parameter, so it needed a major bump, not a minor (K-58;
VERSIONING.md 1.4). 6.0.0 carries that correction.

This request, both ports (rule R-139): the AriaMcpKit callers of NeuronKit and
CognitionKit pass a caller-supplied `now` and a dream session id. The `now` is
the bench clock, read once per request, on the dispatch path, and the first-party
provider executor's wall clock, read once per call, on the Swift first-party
provider path; it reaches `Bias.run` and
`GroundedSynthesis.Input` (in Rust, `GroundedSynthesis` only from 6.0.2); it is
passed to, but not read on, the `ShapedRecall.Input` signal path and
`runAssisted` (corrected in 6.0.2); the selected recall authority carries it
from its construction. `moot_dream` mints
one lowercase hyphenated session id per call at admission and passes it to
`DreamingDaemon.triggerDreamingCycle(now:sessionID:)`. The Rust `moot_dream`
mints it with `Uuid::new_v4().hyphenated()`, the same lowercase 8-4-4-4-12 form
as Swift. No wire or catalog change; the catalog identity (1108f5e6) is
unchanged.

### 5.55.0 -- 2026-10-19

5.55.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 14.2.1 changes, Swift only (ruling R-124; R-130). The `serve` parameter of
`AriaResident.runResidentDaemon` is `(@Sendable ([EstateHostStatus]) async throws
-> Void)?`: the closure is handed the host roster, default host first, then the
mounts in order. A caller that passed a closure with no parameter must accept the
roster. No wire, catalog or Rust change.

### 5.54.1 -- 2026-10-19

5.54.1 is the kit version, shared with ARIA_MCP_SPEC.md.

The 5.36.0 changelog entry that records the installer-bundle regeneration no longer
names the maintainer tool's path; it says "maintainer tooling". The tool is not part
of the published tree (ruling R-137). No wire, catalog or behaviour change.

### 5.54.0 -- 2026-10-19

5.54.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 9 `moot_migration_run` and `moot_migration_confirm` change, both ports (ruling
R-115; CognitionKit K-1 and K-9). `winner_branch_id` of `moot_migration_confirm`
is optional and the input schema has no required key. A confirmation with no
winner is discard-only: it promotes nothing and discards the listed candidates
that the run marked disqualified, and `discard_branch_ids` must then be a
non-empty array of UUIDs. The schema cannot express that, so the requirement is
enforced at argument decode: an omitted winner with `discard_branch_ids` missing
or empty is `invalid_params` (-32602), `data.code` `invalid_argument`, path
`$.discard_branch_ids`, with the message `Argument 'discard_branch_ids' must be a
non-empty array of UUIDs when 'winner_branch_id' is omitted.` The reply's
`promoted_branch_id` is present only on a promotion, so it is no longer required
and a discard-only reply omits it; `status` is `promoted` or `discarded`.
`moot_migration_run` marks disqualified branches and never discards them, so
disqualified candidates stay Active, and count against the 64-active-branch cap,
until a discard-only confirmation releases them. The refusals split in two. A
winner that is unknown, disqualified or terminal keeps the fixed
`orchestration_unavailable` message with `retryable: true`. A listed discard id
that CognitionKit refuses (unknown, not disqualified, or in a terminal status
such as `won`) is `orchestration_unavailable` carrying CognitionKit's action text
as the message with `retryable: false`, because that text names only ids the
caller supplied and their status; nothing is promoted or discarded. The tool
description reads "Confirm one previously returned migration candidate, or
discard disqualified candidates when no winner is named."

The catalog changes and its identity moves from
deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf to
1108f5e64451bba24555d7cca57916867b0c4b3c673e2445f8f9477bd0d95841. In this kit
the registry artifact `Registry/aria-v2-selected-release.json`, both capability
digest tests and the conformance fixtures `aria_v2_mission02_vectors.json`,
`aria_v2_output_schemas_core.json` and `aria_v2_argument_error_parity.json` carry
the change. The embedded installer bundles and the plugin fixtures outside this
kit still carry the old identity; their maintenance is outside this kit.

### 5.53.1 -- 2026-10-19

5.53.1 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 11.1 rule 5 and the moot_memory_list entry (§ 11.5) change. The memory list is
ordered newest event first. Each row's event time is compared at the whole
millisecond the estate stores for it, and rows whose event times fall in the same millisecond
are ordered by memory_id ascending. The order was memory_id ascending alone. The
revision material's scope order token is `event_time_ms_desc_memory_id_bytes_asc`,
so a cursor issued before this change is refused as stale. The memory-list text
sample still prints the header `filing order, unranked`: that is the rendered
literal, unchanged here, and it no longer describes the order. No catalog change;
the catalog identity does not move.

### 5.53.0 -- 2026-10-19

5.53.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 13.3 adds the first-party lane method `mootx01/host/hosted-estates`, which
returns the hosted-estate listing that `GET /api/admin/estates` (§ 13.1) returns.
The request takes no params and needs an id. Its refusals are sealed -32602 and
-32603, and a restricted session gets -32601; an unauthenticated request gets 401
before parsing. § 14.2.1 gains the `estateKit:` parameter of `HTTPServer.init`,
which serves the listing on a serve without dispatcher tooling beside
`estateHosts:`. § 14.4 notes that the in-process entry does not answer the method.
§ 17 gains a row naming the method as Swift only by the declared shape of the
first-party entry (Spec § 13.2; ruling R-130), not as a parity gap. `GET /api/admin/estates` is unchanged. The method is not a catalog
operation, so the catalog identity deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf,
the capability digest and the provider contract version 1.2.0 are unchanged.

### 5.52.1 -- 2026-10-18

5.52.1 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 11.1 rule 1, § 11.9 and § 17 change. The Swift S6 quoter, the vault and dataset
CSV quoting, the CSV line splitting and the field trimming decide per Unicode
scalar and match the Rust port byte for byte. § 11.1 rule 1 states the value
normalization in the same terms: CR and LF each become one space, runs of Unicode
White_Space collapse, and leading and trailing White_Space is trimmed. § 11.9
corrects the round-trip claim: S6 display is not an exact round-trip, because a
backslash is never escaped and a line break inside quotes renders as the same
two-character escape as a literal backslash followed by n. § 17 gains the
open-defect row for the empty string in S6 output, which § 11.9 writes as `""`
and both ports write unquoted. No wire or catalog change; the catalog identity
does not move.

### 5.52.0 -- 2026-10-18

5.52.0 is the kit version, shared with ARIA_MCP_SPEC.md.

`GET /api/admin/estates` (§ 13.1) is one listing in both ports. Each entry gains
`dutyState` (`notStarted`, `starting`, `running`, `stopped`, `unhosted`; § 14.2.1),
an additive key. The entry keys are `estateUUID`, `estateName`, `kind`, `backend`,
`mountState` and `dutyState`, pinned by the shared fixture
`packages/kits/AriaMcpKit/Tests/Conformance/aria_admin_estates_shape.json`. The
listed set is the default estate first, then the registered estates and the host
roster's estates, deduplicated and sorted by UUID text. The Swift listing no longer
includes an estate that the kit holds but this serve neither registers nor hosts.
An estate that is no longer open reads `closed` for backend and mount state. The
open defect in § 17 is removed.

The § 14.2.1 surface gains `EstateDutyState` and `EstateHostStatus` in both ports,
`HTTPServer`'s `estateHosts:` parameter, `ToolDispatcher.registeredEstates`, and
`status` and `dutyState` on the Swift `EstateHost`. In Rust it gains
`EstateDutyState::label`, `EstateHostStatus`, `EstateHost::status`,
`Dispatcher::with_estate_hosts` and the roster field on `ServerConfig`. The catalog
is unchanged and its identity stays deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf.

### 5.51.0 -- 2026-10-18

5.51.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 14.4 (new) records the Swift `FirstPartyInProcessProvider` (ruling R-44), the
in-process owner caller of the stable first-party provider: `discovery`,
`compatibility` (the three-key tuple), `init(estateSession:)` and
`callTool(name:arguments:compatibility:)`. It runs the authenticated `tools/call`
admission, each older admitted compatibility tuple held to its own argument
grammar, under the no-grant recall authority. § 15.1 gains its source file.
Swift only; the Rust port has no counterpart. It is not an MCP tool: no catalog
or wire change, and the catalog identity does not move.

### 5.50.0 -- 2026-10-18

5.50.0 is the kit version, shared with ARIA_MCP_SPEC.md.

`moot_memory_list` accepts `filter: exportable` beside `missing_subject`, in both
ports. The value is a selector only: it lists only drawers whose exportability is
public, the same gate the exportable filter applies to memory search. Rows keep
the unfiltered S2 shape, and the cursor stays bound to the filter it was issued
under. Any other `filter` value is an `invalid_argument` refusal (§ 5.1). The
catalog schema enum for `filter` is `["missing_subject","exportable"]`, so the
catalog changes and its identity moves to deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf.

### 5.49.0 -- 2026-10-17

5.49.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 14.2.1 adds `new_sqlite_for_maintenance_with_report` beside
`new_sqlite_for_maintenance`. It returns the registry and the
`MigrationChainReport` of the offline migration chain the open ran; its
`grant_unreadable_ids` names the grants the grant wire-form hop left unconverted.
`new_sqlite_for_maintenance` keeps its signature and behaviour and returns the
registry only. Rust only; no catalog or wire change.

### 5.48.1 -- 2026-10-17

5.48.1 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 8.1 `moot_lens_divergence` and `moot_lens_overlap`: the Errors entries state
that the comparison estate resolves only from the estates registered with the
dispatcher, so a mounted estate (Spec § 11.7) is refused as `lens_unavailable`
like an unregistered one, in both ports. Before 5.48.1 the Rust port read any
open estate, mounts included, and the Swift port refused every comparison id
because its dispatcher never supplied the registered estates to the lens; both
ports now resolve from the registered estates. No catalog or wire change.

### 5.48.0 -- 2026-10-17

5.48.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 14.2.1 (new): the public surface of the per-estate host and the mount
composition in both ports, the stop report fields and their meaning, and the
Swift-to-Rust mapping of the stop signal (`EstateHostStopSignal` and
`GovernorStop`). § 13.1: the hosted-estates list and its Rust gap. § 15: the
host source files. § 17: the admin estates listing omits mounts in the Rust
port (open defect). § 14.2.1: the Rust `EstateHostConfig` takes `pool_paths`
(`GovernorPoolPaths`, the test override of the governor pool) in place of the
removed `brain_tick_ms`. No catalog or wire change.

### 5.47.3 -- 2026-10-16

5.47.3 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 2.8: a PostgreSQL open error from the Rust host never carries the connection string or any form of its password: as written, percent-decoded or percent-encoded, whether the password is URL userinfo, a URL query `password`, or a key=value `password`; the message identifies the server by its host, or by `configured` when no host can be read. The registry scrubs each open error where it returns, and the Rust serve open scrubs the startup error again before the host prints it.

### 5.47.2 -- 2026-10-16

5.47.2 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 2.8: Swift `aria-mcp` refuses a frozen PostgreSQL open too, before the
PostgreSQL storage is built; Swift `mootx01 serve` never opens PostgreSQL.
Both ports print one line, `ARIA_MCP fatal: frozen PostgreSQL open refused: a
frozen serve never writes, and this open writes the estate's schema, manifest
defaults and recall migrations before it serves`: Rust
`FROZEN_POSTGRES_OPEN_REFUSED` now carries the `ARIA_MCP fatal: ` prefix and
says "recall migrations", as the Swift line does. § 17: the Swift frozen
PostgreSQL open-defect row is removed, the defect is closed.

### 5.47.1 -- 2026-10-15

5.47.1 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 2.8: the `FROZEN_POSTGRES_OPEN_REFUSED` text names the reason the open is
refused: it writes the estate's schema, manifest defaults and estate
migrations before it serves. It no longer says an open cannot tell an existing
PostgreSQL estate from a new one; one database holds one estate and an open
reopens it. When and where the refusal applies is unchanged. No catalog change.

### 5.47.0 -- 2026-10-14

5.47.0 is the kit version, shared with ARIA_MCP_SPEC.md.

§ 2.8: the frozen startup refusals. `MOOTX01_FROZEN=1` with `MOOTX01_HTTP_PORT`
is refused at startup with exit 1 in both ports (each port's message is
listed); a frozen PostgreSQL open is refused in Rust with
`FROZEN_POSTGRES_OPEN_REFUSED`, before any connection writes, from both
`new_postgres_with` and `register_postgres`; a frozen `register_sqlite` of a
missing estate is refused with `FROZEN_SQLITE_FIRST_RUN_REFUSED`, as
`new_sqlite_with` already was, and an existing one opens with the frozen
policy. Each host's frozen HTTP message is listed: the Rust `aria-mcp`
prints the runtime's line with its `mootx01` banner, and `mootx01 serve`
refuses earlier in its own host with its own line. The Rust serve open
creates no estate directory and does not refresh the estate manifest under
the frozen posture. Neither Swift host refuses a frozen PostgreSQL open, and
the ports diverge on frozen `--in-memory` (Swift refuses, Rust serves):
both recorded as open defects (§17). No catalog change.

### 5.46.2 -- 2026-10-14

5.46.2 is the kit version, shared with ARIA_MCP_SPEC.md.

Corrections to match the code in both ports; no wire, schema or catalog change
(the catalog identity stays
d46d21ee7a7c4dc336a150c4a64c535fa30b7f023c1078bdbd66884eed0597e9: 92
operations, 85 with the vault off). Only names, locations, paths, counts and
type signatures were corrected; documented behaviour the code differs from
stays as the contract (below). Per-operation inputs now name the arguments
each input schema declares: `estate_id` replaces `estateID` (on 78 of the 92
operations); on the public lane `memory_id` replaces `id` on the memory
mutations and `from_id` / `to_id` on the connection operations, and
`confirmation` replaces `confirmed` (the Swift first-party lane,
FirstPartyProvider 1.1.0, still accepts `id`, `confirmed` and `location`:
`Sources/AriaMCP/FirstPartyProviderCatalog.swift:61-88`,
`Sources/AriaMCP/FirstPartyProviderCatalog.swift:192-194`);
`palace_path` replaces `path`, `dataset_id` replaces the dataset `id`, `room`
replaces the `location` of `moot_move_memory`, `hydration_level` and
`requester_estate_id` replace their camelCase forms; the dataset predicate
operators are spelled `neq`, `lte`, `gte` and `is_not_null`; inputs written
as "common arguments only" or "exact schema is generated by
`ToolProjection.tools()`" list their arguments, including the `scorer` mode
and `selections` of `moot_reclassify_fdc`. `moot_memory_get` names the Swift
legacy runner that still reads `id` / `ids`. § 2.2 and § 2.3 give the
`AriaMCPWire` types as declared. § 3.2 cites the v2 estate gates for
`estate_id`. § 4.1 and § 4.2 state the projection types and that every
catalog operation carries the `interface` provenance. § 12.4 gives the modes
types as declared. § 12.5 lists the operations that take the zero-results
hint. § 13.2 gives the unlock and lock replies and error statuses both ports
write. § 14.1 gives the dispatcher and server initializers. § 14.2 names the
governor as NeuronKit's `AutonomicGovernor`. § 15 gives the three Swift
library products, the source layout, the Rust crate layout and the dispatch
order both ports run. § 16.2 and § 16.3 run the tests through
`make test-one`; § 16.2 states that the teachme coverage asserts only a
refusal. § 11.10 names `extentDrawerIDs`, `exemplarDrawerIDs` and the
federated recall `data` schema. `mootx01 --version` prints the hydration
converter line before the recall converter line. § 11: the decision-basis
line names the retrieval-shape optimization register instead of an
unpublished file. § 3.5 and § 5 state that every selected operation declares
an `outputSchema` and annotations, and that every input schema sets
`additionalProperties: false`.

Documented behaviour the code lacks stays in the contract and is marked as
an open defect, with one § 17 row each: `teachme` (§ 3.2, restored with the
§ 15.3 teachme pre-check and the § 15.1 guide row), the optional `note` on
`moot_confirm_memory` and on `moot_update_memory` with `confirm`, the
optional `entity` of `moot_fact_timeline` (wire name `subject`), the
undeclared arguments of `moot_lens_apriori`, `moot_hunt_contradictions`,
`moot_recall_vague` (with its port divergence), `moot_lens_complexity`,
`moot_lens_precedence`, `moot_lens_rhythm`, `moot_recall_walk`,
`moot_memory_search`, `moot_recall_shaped` and `moot_file_memory` (nothing
decodes `classificationScheme`), the refused dataset operators `contains`,
`starts_with` and `ends_with`, the `moot_dataset_query` default `limit` of
1,000 and maximum of 10,000 (both ports default to 100 and cap at 1,000), the
optional array of comparison windows of `moot_lens_moment` (declared a
string, refused), the § 11.12 sensitivity advisory (no surface carries it:
`moot_memory_search`, `moot_memory_get`, `moot_estate_status`), the
`aria-mcp` `--version` converter lines (the reference server has no
`--version`), the outgoing-only `moot_connection_search` and incoming-only
`moot_connection_map`, the optional `wing` of `moot_move_memory`, the
required `reason` of `moot_erase_memory`, setting monitoring through
`moot_monitoring_status`, the § 12.1 status protocol block (also its text:
both ports end the first line differently and add a fifth line on modes), the
§ 12.2 `sync:` and `frozen:` lines and
`trace_rows: unavailable`, the cap lines and the § 11.8 connection header
text (both ports miss it and diverge). § 3.2: `estate_id` names the served
estate and any other estate is refused. § 12.5: `moot_list_lenses` and
`moot_list_recipes` are catalog requests and never take the zero-results
hint. `moot_dataset_query` states the 128-node cap on the whole predicate.
§ 17: the unlock-shape row is reconciled.

### 5.46.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 5.46.0 -- 2026-10-13

`moot_erase_memory` `data.outcome` is `tombstoned` | `tombstoned_partially` | `nothing_tombstoned`; a lone target
skipped above the unlock is `nothing_tombstoned`, never partial. The new value moves the capability digest, so the
values are renamed from `erased` / `erased_partially` in the same change. `structuredContent.meta` gains
`skippedNotExportable` (Swift counts an exportable-only caller's non-public lineage siblings; Rust has no
exportable-only setting and reports 0). § 11.11: the reply text says "tombstoned" (`Tombstoned memory`, `Partially
tombstoned memory`, new not-public clause). The catalog identity moves to
d46d21ee7a7c4dc336a150c4a64c535fa30b7f023c1078bdbd66884eed0597e9 (the selected release record, both ports' digest
tests, the mission02 vectors, the embedded install bundles and the plugin fixtures).

### 5.45.0 -- 2026-10-13

Both ports.
`moot_erase_memory` resolves its target by identity only and passes the caller's unlock to the storage tombstone
(LOCUSKIT_SPEC B-8c). A record above the unlock is skipped and counted, never `memory_not_found` and never named.
The reply's `structuredContent.meta` gains `tombstonedCount` and `skippedAboveUnlock`; `data` and the capability
digest are unchanged; a skip makes `outcome` `erased_partially`. § 11.11 text: the refused-sibling reasons drop
"above the sensitivity ceiling" (such records are skipped) and gain "an id that is not a UUID"; new skipped clause
and zero-tombstoned sentence. The Rust authority trait gains `resolve_memory_identity`.

### 5.44.0 -- 2026-10-13

Every model has a GPU fallback, both ports.
`moot_estate_status` data gains the required `fact_models` array (`model`, `requested_unit`, `unit`,
`fallback_reason?`): where each loaded fact-chain model runs on the compute ladder. The catalog identity moves to
272c521fc963420c45f3c37aa9204d37feb1b00a525c8a816bcb5a542673d0c4 (the selected release record, both ports'
digest tests and the embedded install bundles).

### 5.43.1 -- 2026-10-12

Combines the entries of two development lines (one to 5.43.0, the other to 5.34.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 5.34.0 -- 2026-10-10

New operation `moot_recall_composed` (§5.2, §11.10): the composed-recall door
over CognitionKit `ComposedRecall`. One call names the operator for each step,
with no presets: `gather` (recall doors and tunnel chain walks from anchor
memories), `sequence`, `select`, and the picked units' bodies within a
per-unit budget; `end_date` is the as-of bound. Rows are one per returned
member with its unit index, the unit's score columns and `replacedBy`; the
per-stage counts ride `meta.composed`. The tool count is 83, and the selected
catalog identity is
`dd73931d8925ae8d64c9691512e173ade2f225a92c66228c52a822ed2fb8fc49`. Both ports.

### 5.33.0 -- 2026-10-09

§ 7 refusals on the memory-mutation operations: a lifecycle-gate refusal is
`gate_refused` with the shared phrase on every memory-mutation operation, both
ports. The Rust v2 surface answered `mutation_unavailable` for it; the Swift
surface did on every operation but `moot_update_memory`. Every other lower
failure stays `mutation_unavailable`. The catalog identity is unchanged.

### 5.32.0 -- 2026-10-09

`moot_recall_shaped` gains the optional `room` argument: a room name that,
with `wing`, narrows the recall to that room of the wing on every path of the
tool. `room` without `wing` (room names repeat across wings) and an empty
`room` are invalid params. The input schema and the tool description move, so
the selected catalog identity is
`2ec02e3db27f9f61e6b69daf9d1bd4ad297a346b3bcccf180e3b1a94fc9d5a76`. Both ports.

### 5.31.0 -- 2026-10-08

`moot_reindex` builds no wing LSA while wing LSA is switched off: `lanes: "all"`
is the lexicon pass alone and `lanes: "dense"` completes without touching a
wing. The shared `maintenance` receipt gains the optional `lsa_lane` string
(`"disabled"` while the switch is off), so the output schema of
`moot_json_import`, `moot_palace_import`, `moot_reindex` and
`moot_rebuild_status` moves; the selected catalog identity is
`3487017187cf24df921701336d10313de35d197db1972d92ca15503f9adbed3e`. Both ports.

### 5.43.0 -- 2026-10-07

The typed refusal, both ports. `moot_erase_memory` maps GeniusLocusKit's typed
`VerbError.everAcceptedRefused` / `EverAcceptedRefused` to its `gate_refused` reply instead of matching the S-3 text
inside `underlyingEstateFailure`. The reply, code and message are unchanged.

### 5.42.0 -- 2026-10-07

`moot_lens_free_association`: states that
`seed_memory_id` reaches the walk as its canonical lowercase text in both ports (the ruling's premise that Swift
passed the text as sent was false: Swift canonicalizes UUID arguments at decode), and that free association matches
it against tunnel drawer ids up to letter case. No code, schema or catalog change in AriaMcpKit.

### 5.41.0 -- 2026-10-07

Both ports. New operations
`moot_fact_quality_level_status` (effect `read`, frozen read set, installer Allow tier) and
`moot_fact_quality_level_set` (effect `write`, mutation inventory: installer Ask tier, refused on a frozen serve) over
the served estate's `fact_extraction.level.<kind>` rows. The selected catalog is 91 operations (84 with the vault off);
the v2 catalog identity moves to `cad5df36b1c0fada27cbc36f4e6b9b2ad152bfc8f7610726dedd02a80024c352` (registry artifact, digest tests, mission02 vector, frozen-refusal and
argument-error fixtures, embedded installer bundles, plugin fixtures recaptured from both debug binaries).

### 5.40.3 -- 2026-10-07

Review round 6. § 11.11 states the erase reply both ports print. The partial reply reads `Partially erased
memory <id>; <N> sibling(s) kept: ever accepted, above the sensitivity ceiling, or refused by the audit gate.`, where
it read `... sibling(s) refused by the audit gate.`: since K1 B an ever-accepted sibling is refused before the gate.

### 5.40.2 -- 2026-10-07

Review round 2 (finding 6). The 5.40.0 entry is restored to its text; the round-1 changes are recorded in 5.40.1
only, and the `moot_update_memory` Errors bullet cites 5.40.1.

### 5.40.1 -- 2026-10-07

Review round 1 (finding 2, conditions 1-2). The owner path in both messages is `only the estate owner
can remove it; ask the owner rather than act for them`; the estate destroy is no longer named in agent-facing text.
`moot_update_memory` Errors names the `gate_refused` row, both ports: Rust v2 `moot_update_memory` now renders a
gate refusal of the state move as `gate_refused` with the same phrase as Swift (`V2MemoryMutationError::GateRefused`),
where it returned `mutation_unavailable`; `moot_confirm_memory` keeps `mutation_unavailable` in both ports. The two
messages in the 5.40.0 entry read with this owner path.

### 5.40.0 -- 2026-10-07

Both ports. `moot_erase_memory` returns `gate_refused` with
the message `erase failed: this memory was accepted, and accepted memories are audit-grade: no agent confirmation can erase one, even after it is contested, superseded or withdrawn; only the estate owner can remove it, by destroying its estate in moot-mgr` for a memory that was ever accepted, and erases nothing. A `moot_update_memory` reject of an
accepted memory now reads `<verb> failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it, by destroying its estate in moot-mgr`; it no longer offers contest. Swift: `ToolDispatcher.everAcceptedEraseMessage` / `everAcceptedOwnerPath`;
Rust: `interface_tools::EVER_ACCEPTED_ERASE_MESSAGE` / `EVER_ACCEPTED_OWNER_PATH` and
`V2MemoryMutationError::EverAcceptedRefused`. The catalog and its identity are unchanged.

### 5.30.0 -- 2026-10-07

`moot_json_import` resumes: re-sending a seed into an estate that already holds some of
its records writes only what is missing (VAULTKIT_SPEC B-12). Default behaviour, no new
argument and no change to the input or output schema: `drawers_written`,
`facts_written` and `tunnels_created` count this call's writes, and `id_map` carries every
record, written now or already present. A record whose lineage the estate holds with
anything different stays the `mobility_unavailable` refusal.

### 5.29.0 -- 2026-10-07

`moot_json_import` (and the other data-mobility tools, Swift) refusal codes
`storage_busy` and `storage_unavailable` carry a storage failure's real code
and detail instead of `mobility_unavailable` (SPEC 5.18.0). The `maintenance`
receipt's `owed_signals` gains the reason `deferredToDrain` (lane `lexicon`):
the import tail built its bounded share of wing lexicons and left the wing to
the duty drain. No schema or catalog identity change.

### 5.39.0 -- 2026-10-06

Both ports. `moot_jev_judge_set` takes `judge` (`off` only) and
`clear_key`: the key and turning the judge on are CLI-only (`mootx01 jev-judge`). No catalog operation takes a
key-shaped argument (tested over the whole catalog in both ports). Still 89 operations; the v2 catalog identity moves
to `222e75a9ada6ed8ac4ad9deb0ce5fc13b394ed5ff0d7cda59effea1271f215f8` (registry artifact, digest tests, mission02
vector, frozen-refusal and argument-error fixtures, embedded installer bundles, plugin fixtures).

### 5.38.1 -- 2026-10-06

The Jev judge tools' text states when a change reaches a running server (F9), both ports.

### 5.38.0 -- 2026-10-06

Both ports. New operations `moot_jev_judge_status` (effect `read`, frozen
read set, installer Allow tier) and `moot_jev_judge_set` (effect `write`, mutation inventory: installer Ask tier,
refused on a frozen serve) over the served estate's Jev judge rows; neither reports the key. The selected catalog is
89 operations (82 with the vault off); the v2 catalog identity moves to
`368c4d056083a6ea213b475bcd899ca6cd7334ab93039ce4fd858817d4f0c355` (registry artifact, digest tests, mission02 vector,
frozen-refusal and argument-error fixtures, embedded installer bundles, plugin fixtures recaptured from both debug
binaries).

### 5.37.0 -- 2026-10-06

The four recall setting tools read and write the served estate's preferences
table: the `persisted` sentences say `The estate preferences hold <value>, which this server takes at its next start.` /
`The estate preferences are refused; this server keeps the value above.`; `recall_settings_unavailable` means no
installed estate; the two status descriptions name the estate's preferences.

### 5.36.1 -- 2026-10-06

Version PATCH, no signature change. `moot_dream`
Behavior states the reward window, `[now - tickIntervalMs, now]` at the full millisecond; the Rust port read a
single whole-second instant.

### 5.28.0 -- 2026-10-06

The selected catalog identity is now `31f11b777e36adea4cb8cc5141f89249793ccfd066abab26eaaa4259e11d67f7` (the shared `maintenance` data schema of `moot_json_import`, `moot_palace_import`, `moot_reindex` and `moot_rebuild_status` gains the optional `owed_signals`, `owed_signal_count` and `failure`; the registry and the digest tests carry it; the installer bundle copies are regenerated by maintainer tooling). `moot_json_import` and `moot_palace_import` never refuse after their rows are written: a refused or failed derived signal is reported owed with its cause, a tail that cannot run sets `failure`, and the cause is written to stderr. Both ports.

### 5.36.0 -- 2026-10-05

Version MINOR, both ports. Caller instants (§16.1): every caller-supplied instant is read against one accept set (`YYYY-MM-DDTHH:MM:SS`, fixed-width fields, a real day and clock time, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`, applied). Swift no longer reads caller instants with `ISO8601DateFormatter`, so it now refuses single-digit fields, other year widths, `z`, `GMT`, text after the zone, hour 24, out-of-range offsets and `2020-02-30`, as Rust does. The lens instants and `moot_dream` `now` join the set in both ports: Swift accepts fractions there, and Rust requires a zone and applies offsets on the lens instants and refuses `2026-02-31` on `now`. Journal and fact dates still refuse fractions. `moot_recall_temporal` `from` / `to` are checked at the ARIA boundary in both ports (a real day, or an instant without a fraction, normalized to UTC `Z`), refused at `$.from` / `$.to` otherwise; until now an impossible day passed the shape check and an offset was refused. A key is declared only when its UTF-8 bytes equal a declared key's in both ports (Swift admitted a canonically equivalent spelling). The accept set is stated beside each instant argument. Refusal meta (§16.1): every v2 refusal carries `meta` with `build_id`, `capability_digest`, `effect` (catalog) and `completeness` `incomplete`; Swift gains it, Rust already sent it. `moot_file_memory` subject length is `exceeds the subject length contract` with correction `provide at most 120 grapheme clusters` in both ports. Nested `moot_migration_run` entries and plans report `$.entries[i].key` / `$.plans[i].key` (and `$.entries[i].tags[j]`) in both ports. The first unknown key is chosen in UTF-8 byte order in both ports. An unknown memory is `No authorized memory matched the requested reference.` on `moot_memory_get` and every mutation in both ports (Rust said `memory not found`). The catalog identity is unchanged (`bb88417038bf7627364fa13e1b4c44e75e4bf7153c2f4054c85613a60d2b8ea1`). Shared fixtures: `aria_v2_instant_accept_set.json` and `aria_v2_refusal_meta_parity.json` (new), `aria_v2_argument_error_parity.json` (71 cases).

### 5.35.0 -- 2026-10-05

Both ports. `tools/list` advertises `readOnlyHint` from the mutation inventory: `true` exactly for the frozen read set, `false` for every refused tool (§12.2). `moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export` move from effect `read` to `write`: their catalog effect, `moot_help` effect, result `meta.effect` and output-schema `meta.effect` const. `destructiveHint` keeps its rule (a write outside the additive set), so it is now `true` for the three. The capability digest moves: catalog 87 tools, identity `bb88417038bf7627364fa13e1b4c44e75e4bf7153c2f4054c85613a60d2b8ea1` (vault off 80). `moot_hunt_contradictions` stays refused on a frozen serve (ruling R2 B); the §12.2 refused set is unchanged. Ruling R1 A: Swift writes every argument-error `data.path` as JSONPath (§16.1), so both ports match the shared argument-error fixture byte for byte, path included. The Rust port's per-operation argument errors take Swift's message, `allowed`, `correction`, path and check order in every family (§16.1); `moot_update_memory` `set_subject` length is Swift's sentence in both ports; caller-named members render without being parsed and quoted caller input is capped at 64 scalars (§16.1); the shared fixture gains one case per family plus order, member-path and cap cases (49 cases). Rust files a `moot_file_memory` `event_time` offset, and reads a `start_date` / `end_date` instant bound, at the instant it names (it previously dropped the offset), and refuses either without a zone, as Swift does; it accepts Swift's `+hhmm` and `+hh` offsets and fractions of any length, and refuses a signed or over-wide date or time field (Swift refuses `+2020`; a year beyond four digits is refused by Rust, where Foundation returns a wrong date). Open: spellings outside the stated accept set, which Swift's Foundation formatter accepts (examples in §16.1), are refused by Rust. Open: the `moot_file_memory` subject-length wording (§16.1).

### 5.34.0 -- 2026-10-05

Both ports. A frozen serve refuses exactly the mutation inventory's refused set, by tool name. The gate no longer reads the typed effect, so `moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export` (effect `read`, listed in the inventory) are refused on a frozen serve, as §12.2 states; §12.2 names the test that holds the equality. `moot_propose_contradictions` is a mutation in both inventories (installer Ask in both ports; Swift had it as an additive write, Allow). The Rust invalid-argument errors take Swift's shape: the top-level message is the data message, and the shared decoder's wording, `allowed` and `correction` match Swift's (§16.1, table); estate diagnostics and `moot_memory_list` decode through the shared decoder. `data.path` stays JSONPath in Rust and bare in Swift, an open ruling (§16.1). The unknown-tool message is `Unknown tool: <name>` in both ports. A malformed event-window bound on `moot_fact_search` / `moot_fact_timeline` is an `invalid_argument` refusal in both ports (Rust raised a JSON-RPC error). The front-matter description gains its missing 5.31.0 and 5.32.0 summaries. The catalog and its identity are unchanged.

### 5.33.0 -- 2026-10-05

The server recall settings split into a status and a set operation each, on the monitoring pattern: `moot_recall_effort_status` and `moot_recall_candidate_pick_status` (effect `read`, no arguments, in the frozen read set, installer Allow tier) and `moot_recall_effort_set` and `moot_recall_candidate_pick_set` (effect `write`, one required argument, mutation inventory: installer Ask tier, refused on a frozen serve; the `recall_settings_unwritten` recovery names the status operation). The combined `moot_recall_effort` and `moot_recall_candidate_pick` are removed, with no alias. The selected catalog is 87 operations (80 with the vault off); the v2 catalog identity moves to `43b5aaced8727dad51a31708b52d8db52d90fbf4eaf5a6bc59e235787d81e1e8` (registry artifact, digest tests, mission02 vector, embedded installer bundles, plugin fixtures recaptured from both debug binaries).

### 5.32.0 -- 2026-10-04

`moot_recall_effort` / `moot_recall_candidate_pick` data gain the optional `persisted` (what the settings file holds when it differs from the value in force); a refused settings file is refused with `recall_settings_unwritten` and never rewritten; the v2 catalog identity moves to `fc9aa6619c110f06f247ef8386ea57b04fe097cbc3da2270d216b40868aa6cb8` (registry artifact, digest tests, mission02 vector, embedded bundles, plugin fixtures).

### 5.31.0 -- 2026-10-04

Adds `moot_recall_effort` (`effort`: low, medium, high, ultra) and `moot_recall_candidate_pick` (`candidate_pick`: score, legacy), the show-and-set operations of the server recall settings, both ports. Both are mutation tools (`ToolMutationInventory` / `tool_mutation_inventory`): the installer asks and a frozen serve refuses them. The selected catalog is 85 operations (78 with the vault off) and the v2 catalog identity moves to `fc6652e313a8fb7b5a89ed734d1dcb977fb5c36659b73982c4b4e9ff54ffd238`, which the registry artifact, both ports' digest tests, the mission02 vector, the embedded installer bundles and the plugin fixtures carry.

### 5.30.0 -- 2026-10-03

`moot_estate_status` `encoders` entries gain the required `lane` (`recall` |
`bulk`) and `requested_unit` (`neural-engine` | `gpu` | `cpu`), one entry per
encoder kind and lane (encoder compute-unit
preferences from the estate settings' `encoder.compute_unit` and
`encoder.bulk_compute_unit`); required list
`["kind","lane","model_id","requested_unit","unit"]`; both ports, identical
keys and values. The selected catalog identity moves from
`e1be712f12ae5dfe6e460ba2c3c866fac06f9dc6b95a4e2f5777d9e4f7e7f9fb` to
`379a84befa84f1aafdc681f2520a7dc4f2b2f79962a368b1e44cd66ed33f9635` in both
ports; the embedded installer bundles and the plugin fixtures carry it. The
serve's stderr line per encoder reads `mootx01 encoder: estate <uuid>
<model-id> <kind> <lane> on <unit>`, with ` (requested <unit>)` when the
unit differs from the requested one and ` (fallback: <reason>)` when one
is recorded.

### 5.29.0 -- 2026-10-02

Combines the entries of two development lines (one to 5.28.1, the other to 5.27.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first. `moot_estate_status` data carries both lines' fields, `fact_confidence_floor` and `encoders`, so the status output schema's required list names both; the selected catalog is 83 operations (76 with the vault off) and the v2 catalog identity moves to `e1be712f12ae5dfe6e460ba2c3c866fac06f9dc6b95a4e2f5777d9e4f7e7f9fb`, which the registry artifact, the digest tests, the embedded installer bundles and the plugin fixtures carry.

### 5.28.1 -- 2026-10-02

§ 2.3: a request number past the double range is a parse error in both ports;
Swift `JSONValue` no longer passes `JSONSerialization`'s -infinity for `-1e309`.

### 5.28.0 -- 2026-10-02

§ 2.3: a request number reads to the correctly rounded double in both ports.
Swift `JSONValue` reads a long token, which `JSONSerialization` returns as an
`NSDecimalNumber`, through `Double(String)` of its exact decimal
(`NSDecimalNumber.doubleValue` misread 72% of 200,000 random 18-38 digit
tokens). Foundation's 38-significant-digit and exponent limits on such tokens
are stated. No catalog change.

### 5.27.0 -- 2026-10-02

§ 2.3 states the number text of every reply byte: a double is
written as Swift's `JSONSerialization` writes it, C `%.17g`, so a stored
confidence of 1 reads `1` from both ports (Rust wrote `1.0`, and `0.1` where
Swift writes `0.10000000000000001`). Rust gains `aria_mcp::wire_json`; the
shared vector `mcp_number_tokens_v1.json` pins the tokens. Catalog and
capability digest unchanged.

### 5.26.0 -- 2026-10-01

Combines the entries of two development lines (one to 5.22.1, the other to 5.25.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first. `moot_memory_search`'s `formula` / `formula_params` and `moot_review_fact` are both in the selected catalog, 83 operations (76 with the vault off); the v2 catalog identity moves to `7093c4446439f1c40563a5c46fafb9d065dca8176bbc3999027e1543b2d6f550`, which the registry artifact, both ports' digest tests, the mission02 vector and the embedded installer bundles carry.

### 5.22.1 -- 2026-10-01

Version bump for an edit made without one. The canonical-query window
change (documented first, made to hold through the dispatcher in both
ports by a later change) was appended to the 5.22.0 entry: a canonical
`moot_fact_search` / `moot_fact_timeline` query applies the `start_date` /
`end_date` window through `FactQuery.eventAfter` / `eventBefore` before paging,
cursor-bound. No interface change in this version.

### 5.22.0 -- 2026-10-01

Combines the entries of two development lines (one to 5.15.0, the other to 5.21.0). A canonical `moot_fact_search` / `moot_fact_timeline` query now applies the `start_date` / `end_date` window before paging, as § Global modifiers promised, both ports. The two lines numbered some versions independently, so a version number can appear twice below.

The selected catalog carries both lines' added operations, `moot_recall_scoped` and `moot_review_fact`: 83 operations, 76 with the vault off. The v2 catalog identity moves to `3da266ee4492026c8977cb07e7e259b00a01517899ce03dcab4d7081abaacb2e`; the registry artifact, the mission02 vector, the embedded installer bundles and the plugin fixtures follow.

### 5.15.0: 2026-09-30

Fact review (contract 2.0.0 C17), both ports: new `moot_review_fact`
(`accept` / `decline`, refusal `fact_not_provisional`); every fact row carries
`provisional`; `moot_fact_search` takes `filter` (`provisional` / `accepted`);
`moot_estate_status` reports `fact_confidence_floor`. `moot_review_fact` is a
curator-mode core tool and an Ask-tier mutation. The v2 catalog identity moves
to `8d11814d3966db7a803749936423a46d953e38b28c61b3ea6780dc16dd2af715`; the registry artifact, the mission02 vector, the core output
schema fixture, the embedded installer bundles and the plugin fixtures follow.

### 5.14.1: 2026-09-30

§ Knowledge and journal refusals states that the `operation_failed` message text differs between the ports and that Rust compares only the caller-supplied `estate_id`; the 5.14.0 entry names both notes. No contract change.

### 5.14.0: 2026-09-30

Refusal-code parity on the eight knowledge and journal operations (§ Knowledge and journal refusals). The Rust port refused every failure as `estate_unavailable`, retryable; it now refuses as Swift does: `invalid_argument` for a foreign `estate_id` (with Swift's two messages) and for retiring a hidden fact, `source_unavailable` on `moot_file_fact` for a missing or hidden source, and `operation_failed` otherwise, none retryable. Rust connection results omit a tunnel whose endpoint is missing or whose ids are not UUIDs, in tunnel-id order, as Swift does. The per-operation Errors lines name these refusals. The section records that the `operation_failed` message text differs between the ports (the code and `retryable` are the contract) and that Rust compares only the caller-supplied `estate_id`, the registry pairing the admitted estate with its handle.

### 5.13.0: 2026-09-30

The Rust port projects fact source context on `moot_file_fact`, `moot_fact_search` and `moot_fact_timeline` as Swift does: `source_state`, `source_filed_at`, `source_event_time` and `source_superseded_by`, `evidence_quote` when nonempty, and `state` / `source_state` as lowercase state names. It applies Swift's visibility on the same operations and on `moot_retire_fact`: facts whose source is missing or tombstoned are hidden, and exportable-only admission gates facts, sources, successor edges and successors. The Rust catalog fact schema declares the four fields, so both ports advertise the catalog identity `d33cbe45…`. The "does not yet project" note is removed.

### 5.12.2: 2026-09-30

The v2 catalog identity moves to `d33cbe4550b32c6ed6e2e0a932022c2547a13c7b8b3643791c4a502b52268de1`, the digest of the Swift selected catalog as it now stands. The catalog changed after the identity was last regenerated (`moot_recall_shaped` signal/mode grammar, `moot_reindex` scope and lanes, the `maintenance` receipt on reindex and the two imports, fact search and timeline canonical queries with source context on facts, `moot_reclassify_fdc` scorer mode, estate status and recipe `signals`, rebuild `last_maintenance`, distilled compression options) and the identity, the shared mission02 vector, the registry artifact, the embedded installer bundles and the plugin fixtures had not followed. `moot_recall_shaped` is a `mode` owner operation (signal query `mode: "only"`). The Rust catalog matches every operation except the fact source-context fields (`source_state`, `source_filed_at`, `source_event_time`, `source_superseded_by`) on `moot_file_fact`, `moot_fact_search` and `moot_fact_timeline`, which the Rust port does not project; until it does, the Rust digest differs. § moot_fact_search now documents those four fields as Swift-only.


### 5.27.0 -- 2026-10-02

`moot_estate_status.encoders`: the Rust port's unit is the ONNX Runtime
seam's (`neural-engine` on Apple hardware), `cpu` for candle; no schema
change.

### 5.26.0 -- 2026-10-02

`moot_estate_status` data gains the required `encoders` array, `{kind, model_id, unit, fallback_reason?}` per encoder (`span` | `cross`; `neural-engine` | `gpu` | `cpu` | `not-loaded`), from GeniusLocusKit `encoderPlacements(for:)` / `encoder_placements`, empty when no encoder is activated; both ports, identical keys and values. The selected catalog identity is now `fefdacd8714ee6bb59188d845df41e600169518a88636ee6d7b85d360c65ed09` (the status output schema gained the field; the registry, the install bundle, the mission-02 fixture and the digest tests carry it). `moot_drain_status` and `moot_estate_status` report the `wing_lexicon`, `room_topics` and `lattice_score` lanes from the duty queue's last census, with its age in the detail (`, census <N>s ago`) or `, census pending` and 0 before the first census; no schema change for the drain report. The serve prints one stderr line per encoder after activation, `mootx01 encoder: estate <uuid> <model-id> <kind> on <unit>` with ` (fallback: <reason>)` when one is recorded, the same text in both ports.

### 5.25.0 -- 2026-09-29

The selected catalog identity is now `2685020d8662f0f7b8a762679b4437d89d23394cbc8031db1d397877d8fb5995` (the `moot_memory_search` schema gained two keys; the registry, the install bundle and the digest tests carry it). `moot_memory_search` gains `formula` (a `RecallFormula` name; an unknown name is -32602) and `formula_params` (an object of numbers; anything else is -32602): the call's Shape names the Ranker formula and its parameter overrides, absent the estate manifest and then the scoring strategy decide. Both ports; the tool schemas carry the keys. Swift `AriaV2MemorySearchRequest.formula` / `formulaParameters`, Rust `V2MemorySearchRequest.formula` / `formula_params`. The benchmark harness sends them from `--formula` / `--formula-params` so a benchmark is measured once per formula (ARIA_MCP SPEC 5.15.0).

### 5.24.0 -- 2026-09-29

The span encoder's cosine and the cross-encoder's logit are atomic columns of the recall rows (GENIUSLOCUSKIT_SPEC 4.28.0): no verb's ranking fuses them into another lane. `moot_memory_search`'s `signals:` line keeps its labels; `lane_agreement` compares the lexical order (the depth-1000 lexical rank on each span-scored hit) with the span order, and `dense_spread` is the spread of the span cosines, over every returned hit the column scored, not a lexical head. The `moot_recall_shaped` roster is unchanged; `no_encoder` leaves the span column unscored. No argument or catalog shape changes.

### 5.23.0 -- 2026-09-29

`moot_drain_status` and `moot_estate_status` list the derived-signal lanes `retrain_basis`, `wing_lexicon`, `room_topics` and `lattice_score` while a Corpus is registered (GENIUSLOCUSKIT INTERFACE 4.23.0). No schema change; the catalog identity is unchanged.

### 5.22.0 -- 2026-09-28

`moot_recall_shaped` is an owner of the `mode` argument: `mode: "only"` names the signal-read mode that accompanies an explicit `signal` (§recall_shaped), the way `moot_lens_partial_cue` owns its cue mode; it is not the global `mode` modifier, which the door still strips before decode. The selected catalog identity after the derived-signals and event-time lines merged is `1d2c800fe5d0a550999443d89f086179b672000c188ecd3e24d87b2e95f7a199` (both ports; registry `aria-v2-selected-release.json`, mission-02 fixture regenerated). Fact rows carry `source_state`, `source_filed_at`, `source_event_time` and `source_superseded_by` in both ports (the Rust port gains them); `moot_reindex` output is `state` plus the `maintenance` report in the frozen core schemas.

### 5.21.0 -- 2026-09-28

Combines the event-time line's entries (to 5.20.0) with the derived-signals line's entries (to 5.14.1). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 5.20.0 -- 2026-09-28

- `start_date` / `end_date` global modifiers (ruling 2026-09-28): the
  event-time window, stripped at the door and ANDed into the frame of every
  row-returning operation before the fetch; a malformed or inverted bound is
  `invalid_argument` on those operations. Both ports. Help directory text and
  the global-modifiers help fixture carry the entry.

### 5.19.0 -- 2026-09-28

- `ordering` on `moot_memory_search` and `moot_memory_list` takes
  `byEventTimeDesc` (default) and `byEventTimeAsc`; the capture-time
  spellings are gone and the two ports now accept the same strings (Rust
  previously accepted `captureTimeDesc`). Recency is never a weight: a
  ranked verb with a question never returns the newest rows as its answer.
  Catalog identity `a56676d6`; tool count 82. Both ports.

### 5.18.0 -- 2026-09-28

- Every list handed to the AI to pick from carries when its event happened
  (ruling 2026-09-28): `event_time` on every `moot_memory_search`,
  `moot_memory_list`, `moot_federated_recall` and `moot_synthesize` row, on
  both ends of a `moot_hunt_contradictions` candidate, and on
  `moot_recall_similar` / `moot_memory_recall_transcript` rows (absent only
  when the recipe had no drawer for the hit); `eventTime` on
  `moot_lens_free_association` and `moot_lens_successors` rows. Recall-lens
  rows already carried `eventTime`. The catalog identity moves to
  `37248547`; tool count unchanged (82). Both ports.

### 5.17.0 -- 2026-09-28

- `moot_drain_status` and `moot_estate_status`: the `span_encode` and
  `facts.vectors` lane detail adds `encoder off: no active encoder
  recorded` (the estate's `encoder_models` registry holds no active row)
  and `encoder off: active encoder record unreadable` (the registry read
  failed) beside `model: <id>` and `encoder not loaded`
  (GENIUSLOCUSKIT_SPEC 4.22.0: no substitute encoder; the lane is off and
  nothing is encoded). Report shape, tool descriptions and catalog
  identity unchanged. Both ports.

### 5.16.0 -- 2026-09-28

- `moot_recall_scoped`: the cue seeds facts by fact vector and by BM25 over
  each fact's search projection (replacing the subject substring); each seed
  fact's source memory joins the scope, and the memories that state each seed
  fact join as `fact-match`. Rows report `retrievalSource` as `hit`, `fact`,
  `fact-match` or `tunnel`. The recall row schema's `retrievalSource` enum,
  shared by every recall-family tool, held only `anchor|walk|both` while
  scoped rows already carried `hit|fact|tunnel`; it now holds all seven
  values, both ports. The description, intent and output schemas change, so
  the catalog identity moves to `1d232645`; tool count unchanged (82).
- `moot_drain_status` lists the `facts.vectors` lane (GENIUSLOCUSKIT_SPEC
  4.21.0 § FACT_VECTORS) after `span_encode`, under the same condition.
  Report shape unchanged.
- `moot_json_import`: the import tail ends with the fact-vector pass, which
  deletes the span rows of every retired fact still holding them and pays
  every active fact still owed its two span vectors, walking each set once
  in id order so a fact that fails does not hold back the ones behind it.
  It runs after the drawer tail in the background, as the drawer backfill
  does, and loads the estate's span encoder when the estate is provisioned
  for one; with no encoder the facts stay owed for the span-encode duty.
  Report shape unchanged; both ports.

### 5.15.0 -- 2026-09-27

- `moot_recall_scoped`: the scope also holds the source memory of every fact
  whose subject carries the cue; rows report `retrievalSource` as `hit`,
  `fact` or `tunnel`. Both ports. The description and intent change, so the
  catalog identity moves to `219ca6e1`; tool count unchanged (82).

### 5.14.1 -- 2026-09-28

Combines the entries of two development lines (one to 5.14.0, the other to 5.12.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 5.14.0 -- 2026-09-27

- New operation `moot_recall_scoped(cue, query, limit, filter, wing,
  estate_id)`: the question searched inside the neighbourhood a cue names
  (cue hits plus their tunnel far-ends), both ports; §5.2 entry. Tool count
  81 → 82 (vault-on) and 74 → 75 (vault-off); the catalog identity moves.

### 5.13.0 -- 2026-09-27

- `moot_recall_connected`: the catalog description and intent say what the operation does (anchor search, random walk with restart over tunnels and associations from the top three anchors, rank fusion; walked rows rank by walk frequency, not text; `wing` scopes the walk only; `depth` is the walk length per anchor, 4,000 when omitted, clamped to 50,000, and both ports now honour it), both ports; §5.2 entry rewritten to match. The catalog identity moves with the description.

### 5.12.0 -- 2026-09-27

- The `retrieval: degraded` control line names the degraded stages (`retrieval: degraded — unionBest.mmrBudget`) instead of the fixed sentence "one or more ranking stages unavailable", and `capabilities.degraded` becomes the array of stage names (was `true`). Both ports, moot_memory_search compact text and the S1 composer. The stage names are the recall director's own `degradedStages`, unchanged.


### 5.12.1: 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 5.12.0: 2026-09-26

Reconcile selected-signal, canonical-fact, lexicon and attributed-compression interfaces with the other development line's synthesis wing scope and rebuild progress.

### 5.11.0 -- 2026-09-25

`moot_rebuild_status` adds the additive `data.progress` object (phase,
model_id, done, total) while a basis retrain runs, both ports; the Rust
retrain now opens the rebuild span, so `state` reads `running` for its whole
length on both ports (GENIUSLOCUSKIT_SPEC 4.18.0).

### 5.10.0 — 2026-09-23

Document canonical fact wire filters/pages, explicit lexicon expansion and distilled-recall strategy, preservation and per-source compression receipts.

### 5.9.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Add signal/mode grammar, selected read receipt and capability discovery to the three recall tools.
Specify full verbatim selected-source `bestSpan` after privacy projection,
the exact compact text with emitted count including zero, and
`recall_unavailable` with `retryable: false` for lower failures. Preserve successful
missing-provider receipts and legacy previews.

**Other line (2026-09-23):**

`moot_synthesize` takes `wing`, the recall family's scope argument (ruling 2026-09-22: every recall operation defaults to the whole estate and may be wing-scoped). Both ports; the catalog schema and the plugin fixtures carry it. The v2 catalog identity moves to `9167bbceaad04491e1d41c591ac6b871a08cdfcc8ee84728ae72b1d585bd28ec`.


### 5.7.0 -- 2026-09-18

Global modifier `chest_diversity` (`on` / `off`): a per-call override of the `chest_recall_diversity` estate preference on the recall operations, stripped at the door like `mode` and `report_withheld` (ADR-027 D3). Both ports.

### 5.6.0 -- 2026-09-17

Refusal-code parity from the release-qualification pass, both ports: `moot_federated_recall`, `moot_migration_run` and `moot_migration_confirm` answer a lower failure with `orchestration_unavailable` and its fixed message; `moot_review_tunnel` answers a review the estate will not apply with `mutation_unavailable`; `moot_lens_divergence` and `moot_lens_overlap` refuse the serving estate's own id as `lens_unavailable` (a comparison needs a second estate); `moot_json_import` answers a seed file that fails to decode with `invalid_argument` carrying the bridge's message, while an unresolved path stays `mobility_unavailable`.

### 5.5.0 -- 2026-09-17

`moot_drain_status`: the `fact_extraction` lane reads `idle`, `pending` 0, detail `fact_extraction off` when the estate's master preference is off. Both ports.

### 5.4.0 -- 2026-09-16

`moot_drain_status` entries gain optional `detail` and `rejected`; the fact lane's `pending` excludes rejected sources. The v2 catalog identity moves to `c2b614a9099dc2bac3a63358944b781eb81b1c002fa18f556808d51a3a16c275`. Both ports.

### 5.3.0 -- 2026-09-16

Add matrix refresh and pending-reclamation reporting without changing request schemas.

### 5.2.0 (2026-09-16)

`moot_estate_ping` output schema gains the optional `lsa_retraining_degraded` string; catalog identity `dbcb07d723e2beb8002403c30c62ad652df8ce3e97d46191eb820af74861ff59`.

### 5.1.0 (2026-09-16)

`moot_drain_status` lists the `span_encode` lane whenever the embedding
provider is `encoder`, loaded or not, with the detail naming the state.

### 5.0.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 4.7.0 -- 2026-09-15

`moot_drain_status` always lists the `fact_extraction` lane: `pending` is
the count of drawers still owed fact extraction for the active recipe
(bit 28 clear), `state` is `draining` while any drawer is owed and `idle`
once none are. The report shape (`drains: [{name, state, pending}]`) is
unchanged. Both ports.

### 4.6.0 -- 2026-09-14

Added `moot_recall_similar` (catalog identity `similar_recall`, effect
read) under the recall family in both ports: the paraphrase door over the
whole-record LSA lane through the CognitionKit `similar_recall` recipe.
Arguments `query` (required, non-empty), `limit` (1–50, default 10),
`estate_id`. Rows carry the `moot_memory_recall_transcript` shape
(`memory_id`, `room`, `excerpt`, `score`, `fetch`); no evidence block.
Tool count 80 → 81 (vault-on) and 73 → 74 (vault-off); the capability
digest moves with the descriptor set. Classified as a pure read in both
ports' mutation inventories and installer permission tiers.

### 4.4.0 -- 2026-09-14

The drawer subject contract is 120 grapheme clusters at every enforcement site
in both ports. Updated two entries:

- `moot_file_memory` §7.1 Errors: "120 Unicode scalars" → "120 grapheme clusters",
  and the parenthetical updated to the Rust error string "provide at most 120
  grapheme clusters".
- `moot_update_memory` §7.2 Errors (mutation=setSubject): "120 characters" →
  "120 grapheme clusters", and N described as the grapheme-cluster count both
  ports report, citing the Rust error string "is required and must contain 1 to
  120 grapheme clusters before trimming for set_subject".

Lines 735 (`moot_file_fact`) and 2434 (historical changelog entry) are left
unchanged: `moot_file_fact` subject is a different noun outside this ruling.

Both entries also corrected the error shape: the subject-length refusal is a
thrown JSON-RPC `invalidParams` error (code `-32602`, path `$.subject`), not
an `isError: true` result. The Rust decoder messages are quoted verbatim; the
Swift twin message is `"Argument 'subject' exceeds the subject length
contract."`. Neither port reports a count in the refusal.

### 4.3.0 -- 2026-09-14

`moot_list_lenses` output is now contractually ordered alphabetically by
tool name. Both ports sort explicitly; the ordering no longer depends on
the registry's internal container order.

### 4.2.0 -- 2026-09-13

Added `moot_memory_get(depth: "skim")` and its preview-only `skim` object:
`text`, `complete`, `budgetHonored`, and `savings`. Retains id and full-fetch
reference. Corrected the public get argument names to `memory_id`/`memory_ids`.

### 4.1.0 -- 2026-09-13

Added the default-off report_withheld modifier, conditional sensitivity-only meta
count, ranked topK keystones hydration definition, and unchanged-schema contract.

### 4.0.0 -- 2026-09-11 (BREAKING)

The four work-packet operations are retired from the ARIA surface, both
ports: `moot_file_packet` (§6.1), `moot_packet_get`, `moot_packet_list`,
and `moot_packet_lineage` (all three formerly §10.4-§10.6). The Swift
package's `WorkPacketKit` dependency is removed from `AriaMcpKit`; the
Rust port never carried a packet implementation. Stored packet drawers
already in an estate are unaffected: this is a surface retirement, not
a schema change, and no migration step is required. `.interface`
provenance (§4.2) and the capture family summary (§6) drop the packet
mention. Tool count is now 80 (vault-on, the default) / 73 (vault-off),
down from 84 / 77.

### 3.12.0 -- 2026-09-11

§3.2 rewritten to document the global-modifier contract: `mode` is stripped
at the ARIA door before any operation decodes its arguments (it is no longer
injected into per-tool input schemas); it is documented once, in the
`moot_help` directory response under the `global_modifiers` key; owner
operations that declare `mode` in their own input schema are excluded from
door stripping; `ARIASessionProtocol` names the modifier.

### 3.11.2 -- 2026-09-09

§11.6 capabilities paragraph extended: one sentence added stating that the distillation measurement covers only the rows actually emitted carrying a `distilled` field, after the row cap and privacy projection, using the CognitionKit measurement; the v2 surface sums per-row `originalTokenCount` and `tokenCount` from the recipe.

### 3.11.1 -- 2026-09-09

`moot_recall_distilled` Output entry (§5) updated: Output now states `capabilities.distillation` and the compact-text savings display line; Sample points to §11.2 and §11.6. §11.2 distilled recall sample extended with the display line appended after the indented continuation. §11.6 `capabilities` keys paragraph extended: `distillation` added (distilled recall only, always present, keys listed, `skim` optional); `moot_recall_distilled` declared as carrying its own `data` schema with `capabilities` and `distillation` required; shared capabilities schema of all other operations noted as unchanged.


### 3.11.0 -- 2026-09-09

moot_reclassify_fdc promoted to a real v2 write path: adds apply, mode, limit arguments; output moves to 18-field structuredContent.data contract (content[0].text carries a compact human report truncated at 512 scalars); moot_estate_status data gains fdc_recalculation field (current/missing/stale).

### 3.10.2 -- 2026-09-09

§12.5 coaching triggers wired to the v2 surface: AriaV2Coach/v2::coach implements all six triggers; the v2 envelope gains a new hint slot (structuredContent['hint'] + appended 'hint: …' line in content[0].text) and a periodic coaching block appended to content[0].text at the controlled cadence; estate-provisioned coaching_calls and sticky_enabled apply via applyPreferences on the first dispatch call.

### 3.10.1 -- 2026-09-10

Front-matter description was missing 3.9.1 and 3.9.2 entries (the
description ran 3.9.0 straight to 3.10.0). Added, summarized from those two
entries below. No contract change.

### 3.10.0 -- 2026-09-09

Added four previously-undocumented catalog entries: `moot_memory_recall_transcript`
and `moot_propose_contradictions` (§5.2 and §9.2 respectively), and
`moot_help` and `moot_monitoring_set` (§10.1 and §10.2 respectively, the
latter alongside its `moot_monitoring_status` read counterpart). Tool count
is now 84.

### 3.9.2 -- 2026-09-09

v2 surface adoption: v2 catalog is now the only published surface (git tag
ARIAv1-Terminus marks the last commit before the v1 surface was removed).
Tool name updates: `moot_federated_search` renamed `moot_federated_recall`
(§8 federation family), `moot_run_migration` renamed `moot_migration_run`,
`moot_confirm_migration` renamed `moot_migration_confirm` (§9 migration
family). `moot_recollect` removed; recorded in §16.3 retired-names list.
`dispatchableUnadvertisedTools` removed from the frozen-posture read-set
description (§12.2): no unadvertised dispatchable names remain.


### 3.9.1 -- 2026-09-09

`ARIAServerConstants` (in `AriaMCPWire`) added to §14.3: documents the single
stored declaration for `noSubjectMarker` so consumer targets that link only
`AriaMCPWire` have an interface reference. `ResultComposer.noSubjectMarker`
forwards to it; the compiler enforces parity.

### 3.9.0 -- 2026-09-08

§2.8 corrects the `--in-memory` description. The estate starts empty: the
catalog record is resolved only to validate the selector argument; its content
is NOT loaded. The command-table row now reads
`aria-mcp --in-memory  a fresh empty estate on the in-memory backend (record
resolved for validation only)` and the explanatory note is updated to match.

### 3.8.0 -- 2026-09-08

New §2.8 records the `aria-mcp` command line, which both ports now parse from
one table: the four accepted invocations, `--help`/`-h` printing the usage
line and exiting 0, and the four refused shapes (unrecognised argument, `--db`
without a value, `--db` followed by a flag, repeated `--db`), each exiting 1.
The Rust port previously exited 2, accepted `--db a --db b` last-wins, and
took `--db --in-memory` as an estate named `--in-memory`; the Swift port had
no `--help`.

`--in-memory` is one rule across `aria-mcp` and `mootx01 serve`, both ports:
the catalog opens and the record resolves before the backend is chosen, and
the estate is then served TRANSIENT, no federation identity, no charter
drawers. The Rust `aria-mcp` skipped the catalog entirely and the Swift ports
federated when the record was registered.

The 120 of the subject contract is stated as 120 Unicode scalars, the unit
both ports count and both `moot-bridge` ports cut a derived subject on. Swift
counted grapheme clusters, so a subject of combining sequences could pass the
Swift check and be refused by the Rust one.

### 3.7.0 -- 2026-09-07

The `moot_recall_shaped` roster under the dark switches, both ports: with
`DenseFamilies` / `dense-families` the roster holds 37 names (`ppmi_forward`,
`nmf_forward`, `anti_redundant_nmf` beside the 34 of a `WholeRecordDense`
build); `lsa_forward` and `anti_redundant_lsa` exist only in an `LSA` /
`lsa` build (39 names), the switch of their own LSA moved to on 2026-09-07
(GENIUSLOCUSKIT_SPEC 3.8.0). The product build is unchanged at 26 names.
`mootx01 upgrade` gains the whole-record vacuum step, whose one output line
(`whole-record vacuum: N float row(s), M graph row(s) deleted; B bytes
returned to filesystem`, or `nothing to reclaim`) is byte-identical in both
ports.

### 3.6.0 -- 2026-09-07

The discrimination cap reads the span rerank stage alone, both ports:
`RecallDiscrimination.denseLaneDark(spanRerankRegistered:)` /
`recall_discrimination::dense_lane_dark(span_rerank_registered)` is true when
no span rerank stage is registered on the estate. The whole-record dense lane
left the default build (GENIUSLOCUSKIT_SPEC 3.7.0), so its status is no longer
an input. The `moot_recall_shaped` roster follows `RecallShape.presetNames`:
26 names in the product build (`conceptual`, `associative`, `consensus`,
`ri_forward`, `anti_redundant_ri`, `float-l2`, `float-dot` exist only in a
`WholeRecordDense` build, with `whole_record_baseline`). The Rust
`moot_fact_search` no longer appends a `recall_provenance: dense_lane:` line
(the Swift port never did and 2.0.0 removed the line from the surface); the
Swift `moot_fact_search` no longer runs a probe recall whose only output was
the discarded dense lane status. The `moot_recall_precise` composition list
drops `dense-fused` (NEURONKIT_SPEC 1.23.0). The `AriaMcpKit` package gains
the `WholeRecordDense` trait, which compiles the resident adapter's float
index duties and enables the trait in NeuronKit, GeniusLocusKit and CorpusKit.

### 3.5.0 -- 2026-09-07

The live sensitivity grant ceiling now floors the two remaining filing
surfaces. `moot_file_packet` (Swift; the packet tools have no Rust twin)
takes an optional `sensitivity` argument in the `moot_file_memory` shape:
an omitted `sensitivity` files at the grant's tier, an explicit tier at or
above the ceiling is kept, an explicit lower tier returns `isError: true`
with the `moot_file_memory` refusal text and writes nothing, and the
`packet_filed:` block ends with `sensitivity: <tier>` while a grant is
live. WorkPacketKit's `store` gains the `sensitivity` parameter that
carries the tier (WORKPACKETKIT_INTERFACE 1.1.0). The opt-in `memory`
adapter, whose schema is Anthropic's and carries no sensitivity argument,
floors its content-bearing writes without one, both ports: `create`,
`str_replace` and `insert` file at the higher of the tier the write would
otherwise carry and the grant's tier, and append `sensitivity: <tier>` to
the contract reply while a grant is live; `rename` and `delete` are
unchanged; with no grant live every reply keeps Anthropic's text exactly.
A file filed restricted or secret is outside the adapter's no-grant read
posture until read through a grant-aware tool. The `tools/list`
descriptions of `moot_file_packet` and `memory` state the rule. Permission
tiers unchanged (Allow). Tests: `PacketToolsTests.filePacket*` and
`WorkPacketStoreTests` sensitivity cases (Swift),
`MemoryToolAdapterSensitivityTests` grant cases (Swift) and
`memory_create_under_restricted_grant_files_restricted_and_names_it` and
siblings in `memory_adapter_tests.rs` (Rust).

### 3.4.0 -- 2026-09-07

`moot_file_memory` files at the live sensitivity grant ceiling, both
ports. The checkpoint and handoff notes the context-meter hook asks for
summarise whatever the session recalled, including material read under a
restricted or secret grant, and a note filed with the default `normal`
tier stayed readable after the grant expired. The write side now reads
the same `SensitivityGrantLedger` as `moot_memory_search` and
`moot_memory_get`: an omitted `sensitivity` files at the grant's tier, an
explicit tier at or above it is kept, and an explicit lower tier returns
`isError: true` with
`"sensitivity <requested> is below the live grant ceiling <ceiling>: while a <ceiling> grant is live a memory files at <ceiling> or higher. Omit sensitivity to file at the ceiling."`
and writes nothing. While a grant is live the reply adds a fourth line
`sensitivity: <tier>`; with no grant live the argument, the default and
the three-line reply are unchanged. The `tools/list` description of the
`sensitivity` argument states the rule. Permission tier unchanged
(Allow): the floor lives on the server, so the installer's allow-tier
default needs no prompt to hold it. `moot_file_packet` and
`moot_write_journal` carry no sensitivity argument and are unchanged. The
context-meter hook's rungs and recovery text now say the same thing
(file at the highest sensitivity recalled under a grant, name it in the
call, the handoff is read back under the same ceiling). Tests:
`FileMemorySensitivityCeilingTests` (Swift) and
`file_memory_omitted_sensitivity_under_restricted_grant_files_restricted`
and siblings (Rust).

### 3.3.0 -- 2026-09-07
`moot_packet_get` and `moot_packet_lineage` enforce the sensitivity ceiling
(Swift; the packet tools have no Rust twin). Both readers now go through
WorkPacketKit's frame-gated fetch (WORKPACKETKIT_SPEC 1.0.0 § 4 I-6): the
`.currentlyBelieve` state gate, the wing and `work-packets` room, the
adjective sensitivity ceiling (the estate default `.elevated`, lifted only
by a live restricted or secret grant on the dispatcher's
`SensitivityGrantLedger`, the same ledger `moot_memory_get` consults) and an
unconditional drop of provenance Restricted/Secret rows. A gated row is
reported with the not-found shape an absent id gets, so `drawer_id` cannot
confirm hidden content exists. `moot_packet_lineage` gates its root before
traversal and omits gated antecedents from the reported thread. Both tools
gain an optional `wing` argument (default Agentic Memory), matching
`moot_file_packet` and `moot_packet_list`, so packets filed into another
wing stay reachable under the wing-scoped read. Permission tier unchanged
(Allow). No change to `moot_packet_list`, which already read through a
frame.

### 3.2.0 -- 2026-09-06

`moot_memory_search` answer block: the `signals:` line keeps its labels and
shape, and its values now come from the span rerank stage
(GENIUSLOCUSKIT_SPEC 3.2.0). `lane_agreement=<m2>` is the agreement between
the lexical head order and the span-encoder reranked order of the
span-scored hits (1.00 when the encoder confirms the lexical order, 0.00
when it reverses it or when no hit carries span evidence);
`dense_spread=<m3>` is the spread of the span cosines over those hits.
`margin=` and `containment=` are unchanged, as are the thresholds, so an
estate with an active encoder now reports `confident` and `intermediate`
where every multi-hit answer read WEAK; an estate with no encoder still
reads WEAK on multi-hit answers. The discrimination cap (`high` →
`medium` with the "semantic lane dark" caveat) fires only when no span
rerank stage is registered on the estate (since 3.3.0 the stage is the whole
predicate); `RecallDiscrimination.denseLaneDark(spanRerankRegistered:)` /
`recall_discrimination::dense_lane_dark` is the seam, both ports. Estates
created after this version are encoder-active from their first open
(GENIUSLOCUSKIT_SPEC 3.2.0 registry seeding); the app bundle must still
carry the Arctic model folder.

### 3.1.0 -- 2026-09-06

`moot_memory_search` answer block parity (answer:always|auto). The Rust
reply renders the lines Swift `runMemorySearch` renders: `confidence:
confident|intermediate` (the level name; it read `high|medium`),
`citations:` with up to five ids (it showed three), and `signals:
margin=<m1> lane_agreement=<m2> dense_spread=<m3> containment=<m4>` with
the two-decimal values in shortest form (it read `m1= m2= m3= m4=` with
three decimals). The Rust port composes no answer text, so its `answer:`
line stays absent; Swift's stands. The gate inputs agree too: Rust reads
m4 as false with no composed answer, the Swift rule, and its citation ids
are the first five hydrated drawer ids (GENIUSLOCUSKIT_INTERFACE 3.1.0).
On one served-style fixture (seven charter hints, one filed memory, dense
lane dark) both ports return the identical eight rows with identical lane
scores and both classify WEAK; the Rust `sticky_recall_auto_e2e_dispatcher`
test now runs on the Swift twin's bare-estate fixture, files its seed with
the required `location`, and pins the line shape.

### 3.0.0 -- 2026-09-06

Corrected candidate-row examples and structured hydration. Removed stored
adornment projections and the contentFallback representation. Recorded the
removed force-redistill service.

### 2.16.0 -- 2026-09-05

One index composition (CorpusKit spec 1.28.0, GeniusLocusKit spec 2.23.0).
`moot_estate_status` no longer prints `index_composition_policy: <id>`;
`frozen:` now follows `sync:` directly, both ports. The benchmark harness
`RunEnvironment` and the matrix rows drop the `index_composition_policy`
field, and `MOOT_INDEX_COMPOSITION` is read nowhere. `mootx01 db composition`
is gone from both ports (`db` keeps create, list, open, delete).

### 2.15.0 -- 2026-09-05

Encoder Rerank Program, integration. The two dark mint tools
(`moot_run_adornment_pass`, `moot_register_adornment_minter`) and the
`MOOTX01_MINT_TOOLS` launch gate are removed in both ports; the frozen
refused set is the three advertised tiers only. `moot_estate_status` no
longer carries the `adornment_miner` lines. `depth:distilled` on
`moot_memory_get` renders inline in both ports; the
`source: content (not yet distilled)` marker and the `moot_distill` hint are
gone. Rust `tools/list` no longer advertises `moot_distill` / `moot_redistill`
(parity with 2.14.0).

### 2.14.0 -- 2026-09-05

S1/S2 row schema updated. Text format: 7 columns → 6 columns.
`firstSentence` renamed `bestSpan` (best content span from the highest-ranked
SpanRerankHit, 60-word cap, falls back to first body sentence when no span
hit is available). SSC column becomes `sscFacts` (raw string, e.g. `kind:
hobby, entity: painting`; stubbed as `-` until schema-19 drawer.sscFacts
lands). Adornment column retired from both text and structured rows;
`adornment`, `adornments` keys removed from the structured result schema.
Structured row now carries `bestSpan` and `sscFacts` in place of the
old SSC object and firstSentence string. `moot_distill` and `moot_redistill`
marked retired in §9.2; their entries replaced with retirement notices.
Tool count: 82 → 80.

### 2.13.0 -- 2026-09-05
`moot_file_fact` oversize subject now returns `isError: true` with the
contract message, both ports. Previously the Swift port returned a JSON-RPC
`invalidParams` error while Rust returned a successful result; both now
produce a uniform `isError` result.

### 2.12.0 -- 2026-09-05
`moot_memory_search` reaches reply parity across the ports. The
Rust reply is composed through the shared S1 composer exactly as the Swift
reply is: the adornment text is column 5 of the row (the separate
`adornment:` line is gone), the structured row carries `score`,
`eventTime`, `firstSentence`, `adornment`, `adornments`, and `room` (it
carried `id`, `subject`, `room`, `content` before), the always-on
`recall_provenance:` line that 2.0.0 removed from this surface is gone
from the Rust reply too (the `retrieval: degraded` control line stands in),
and the advertised `explain` argument is honoured: both ports follow each
row with the recall engine's explanation block (§11.2 documents the
grammar). Swift is unchanged. Rust GLK fills `RecallHit.explanation` with
the same lines as Swift and `RecallHit.sources` with the candidate-supply
lanes only (GENIUSLOCUSKIT_SPEC 2.16.0).

### 2.11.0 -- 2026-09-04
Subject-length contract violations on `moot_file_memory` and `moot_update_memory`
(`mutation=setSubject`) now surface as `isError: true` results rather than JSON-RPC
`invalidParams` errors. MCP clients render JSON-RPC errors as a bare "Tool execution
failed" with no message; the `isError` surface puts the contract text in front of the
model so it can compress the subject and retry. Both ports fixed (Swift `ToolDispatch.swift`,
Rust `interface_tools.rs`). §16.1 updated to document the distinction. Verb error sections
for `moot_file_memory` and `moot_update_memory` updated with the exact error text.
Missing `subject` (absent field) remains a JSON-RPC `invalidParams` error: that is a
malformed call, not a runner-level refusal.

### 2.10.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 2.9.0 -- 2026-09-03
Frozen posture closes the gated-tool escape, both ports. `memory`
(`MOOTX01_MEMORY_TOOL=1`) is classified per call under a frozen serve: `view`
proceeds; `create`, `str_replace`, `insert`, `delete`, `rename`, and a missing
or unknown command return the `isError` text `estate is frozen (serve
--frozen): memory command <command> is not a read command and was refused`,
before the adapter runs and before session state records the call. The two
dark mint tools (`MOOTX01_MINT_TOOLS=1`) join the refused inventory as
`darkMutationTools` / `DARK_MUTATION_TOOLS` and are refused by name. The
inventory gains an explicit read set (`frozenReadTools` / `FROZEN_READ_TOOLS`)
and a command map (`frozenReadCommands` / `FROZEN_READ_COMMANDS`); a
completeness test in each port asserts every tool a serve can dispatch, under
every combination of `MOOTX01_VAULT`, `MOOTX01_MEMORY_TOOL`, and
`MOOTX01_MINT_TOOLS`, is in exactly one of the three sets, so a future tool
cannot reach a frozen serve unclassified. `moot_file_packet` (Swift) is
triaged as an additive write. § 12.2 rewritten.

### 2.8.0 -- 2026-09-03
`moot_estate_status`'s `index_composition_policy: <id>` line reports the
estate's stored index composition setting (GeniusLocusKit spec I-23), the
policy the wired Corpus runs under, and `none` when no Corpus is wired; both
ports read it through the kit (Swift `kit.indexCompositionPolicy(for:)`, Rust
`EstateCoordinator::index_composition_policy`), and the Rust handler no
longer reads `MOOT_INDEX_COMPOSITION`. The benchmark harness
`RunEnvironment.index_composition_policy` is the stored id captured from this
line through the lane's own MCP client while the measured estate is
connected (the matrix lane records it per row, one database per row). The
setting is changed with `mootx01 db composition --set`, which rebuilds every
index lane in the same command.

### 2.7.0 -- 2026-09-03
`moot_redistill` was advertised by `tools/list` in both ports (Swift tool
count 82 with vault, Rust 78 with vault) and documented in § 9.2. The Swift
recipe tool and its CognitionKit recipe were restored; the Rust list gained
the entry for the handler it already dispatched. Both tools were retired in
2.14.0.

### 2.6.0 -- 2026-09-03
Frozen serve posture. `mootx01 serve --frozen` (or `MOOTX01_FROZEN=1`; the
flag wins) serves an estate as a read-only, side-effect-free snapshot over
stdio, both ports: no detached dreamer or drainer is spawned at startup, on
the periodic trigger, or at exit; `moot_memory_search` runs with internal
recall origin (no recall-trace rows, no dreaming enqueue); dereference verbs
write no reward mark; and every tool in the mutation inventory
(`AriaMCP.ToolMutationInventory` / `aria_mcp::tool_mutation_inventory`:
additive writes, mutations, erasure) returns an `isError` tool result with
the text `estate is frozen (serve --frozen): <tool> is a mutating tool and
was refused`, before any runner fires and before session state records the
call. `teachme:true` is still answered. `moot_estate_status` gains a
`"frozen: true|false"` line immediately after `index_composition_policy`.
The combination with `--http` / `MOOTX01_HTTP_PORT` is refused (the resident
daemon runs background workers), and a frozen stdio serve refuses to forward
to a live resident serving the same estate. The mutation inventory moved
from the two installers into the kit so the installer's permission tiers
and the frozen refusal read one table. The benchmark harness sets
`MOOTX01_FROZEN=1` on every read-only artifact serve it launches.

### 2.5.0 -- 2026-09-02
Dark mint tools gated at launch (codex finding 16). `moot_run_adornment_pass`
and `moot_register_adornment_minter` (§ 9.2) dispatch only when the serving
process was started with `MOOTX01_MINT_TOOLS=1` (§ 4.2); the variable is read
once per process, and without it `tools/call` for either name returns the
standard unknown-tool error in both ports. `moot_run_adornment_pass`
`batch_size` is clamped to `ADORNMENT_PASS_MAX_BATCH_SIZE` (5000). The
benchmark mint driver sets the variable on the serve it launches. The
advertised tool surface is unchanged.

`moot_estate_status` response stats array gains
`"index_composition_policy: <id>"` entry (e.g.
`"index_composition_policy: lex=original;dense=distilled"`). The value is the
`IndexCompositionPolicy.id` of the policy active for this estate open.
`"index_composition_policy: none"` when no estate is open. Benchmark harness
`RunEnvironment` gains the `index_composition_policy` field (snake_case CodingKey)
populated from the `MOOT_INDEX_COMPOSITION` env var at run start.

### 2.4.0 -- 2026-08-26
Ladder merge. Two development lines each
minted entries in the 1.4x-1.5x range for unrelated changes while this
document was being reorganized to 2.x. The other line's entries are preserved
verbatim in the companion changelog under a repair heading; their
self-labels are historical text and do not index into this ladder.
No contract change in this entry.

### 2.3.0 -- 2026-08-26
Per-operation template pass (structural, no contract change). Every tool
entry in the six-family catalog now uses one fixed template: Purpose,
Input, Behavior, Output, Errors, Sample, Conformance. Compact family
tables replaced by per-tool blocks; the shared dataset-schema and
vault-job facts moved into the owning tool entries; the advanced lens
arguments moved into each lens entry. The 2.1.0 maintenance-status
entries are folded into the catalog: `moot_rebuild_status` now has a
catalog entry, `moot_drain_status` records the `dreaming` lane and
`moot_estate_status` records the composite condition surface. Payload
samples unchanged byte for byte.

### 2.2.0 -- 2026-08-26
NEW dark tool `moot_register_adornment_minter` (§ 9.2):
registers one full adornment-minter descriptor through the product
surface and atomically replaces the active set with exactly that
minter. Dark like `moot_run_adornment_pass`: dispatched by name,
never in `tools/list`, so the advertised tool count is unchanged.
The benchmark mint subcommand calls it once per restored estate
before looping `moot_run_adornment_pass` (now called with an
explicit `batch_size`) to debt exhaustion.

### 2.1.1 -- 2026-08-26
Vocabulary: the S1 fourth column's acronym is
defined at its first use, SSC = Semantic Search Candle. The typed
intermediate renames to `SemanticSearchCandleData` in both ports
(`renderSscText`/`render_ssc_text` → `renderSemanticSearchCandleText`/
`render_semantic_search_candle_text`; row field `ssc` →
`semanticSearchCandle`/`semantic_search_candle`). Wire shapes are
unchanged: the structured `ssc` key, all row grammars, and every
rendered payload are byte-identical.

### 2.1.0 -- 2026-08-26
Maintenance status surfaces (Bob rulings 2026-08-26): NEW tool
`moot_rebuild_status`, the derived-state rebuild OPERATION status
(`rebuild: running | idle`; reindex backfill / basis retrain +
re-embed, whoever triggered it). A rebuild is not a drain, so it never
appears in `moot_drain_status`. `moot_drain_status` gains the
`dreaming` lane (the recall-event dreaming queue: a genuine queue
drain, paid down out-of-band; the benchmarker's encode barrier
denylists it). `moot_estate_status` becomes the composite condition
surface: its body now appends the drain report and the rebuild line;
the narrow tools remain the cheap machine-polling surfaces. Tool count
80 → 81.

The full entry ladder (1.0.0–1.59.0 and onward) lives in
[ARIA_MCP_INTERFACE_CHANGELOG.md](ARIA_MCP_INTERFACE_CHANGELOG.md).
Current entry:

### 2.0.0 -- 2026-08-25

Adopted consolidation (Bob approval 2026-08-25) replacing the 1.59.0
document body: six-family tool catalog (§§ 5–10); § 11 full result-format
grammar catalog with Samples (row-grammar rules, fixed-column canonical
row, control-line grammars, S2–S6 shapes, lossless tabular encoding,
structured base-row-plus-extensions schemas, zero/one/many
active-adornment composition with the ordered structured `adornments`
array); sensitivity-advisory relocation to tool descriptions +
estate_status; `ack` removed from recall_distilled. History externalized
to ARIA_MCP_INTERFACE_CHANGELOG.md; drafting record (0.1.0–0.3.0): the
archived proposed ARIA specification and interface pair.

Proposal-draft ladder (retained verbatim for the record):

### 0.3.0 -- 2026-08-25

Specified the fifth-column grammar for zero, one, or many active adornments.
Added the ordered structured `adornments` array with `minterID` and `text`,
while retaining `adornment` as the exact composed text field for additive
compatibility.

### 0.2.0 -- 2026-08-25

Integrated the decided retrieval return-shape contract
(RETRIEVAL_SHAPE_OPTIMIZATION_2026-08-25, register R1–R16). § 11 rebuilt
as the full grammar catalog: row-grammar rules (separator guarantee,
fixed columns with `-` absence placeholders, truncation, per-surface
ordering including request-order batch get with duplicate-id semantics,
caps, empty states); the canonical S1 row and its federated/vague/
distilled forms (ack ceremony deleted); the deviation-only control-line
grammars including the degradation line (the always-on
`recall_provenance:` line is removed: stage/lane vocabulary is
log-side); the synthesis document form (scaffold fields removed;
normalized-cue `query:` line); S2 enumeration grammars; the S3 full
record pinned from renderer readback; S4 fact rows (search + time-major
timeline); S5 edge rows; the S6 tabular grammar with lossless value
encoding; the structured base-row schema with surface extensions, typed
`ssc`, capability metadata, synthesis `cues`/`summary`, complete lens
extents, and structured tabular results; sensitivity-advisory
relocation to tool descriptions + estate_status (§ 11.12). § 5 reply
cells updated; `ack` removed from recall_distilled's arguments.

### 0.1.0 -- 2026-08-25

Created the proposed consolidated interface reference from the four ARIA source
documents. Integrated the six-family taxonomy, grouped shared schemas and wire
formats, separated behavioral authority into the companion Spec, isolated
source discrepancies, and retained the original documents unchanged.

## Earlier entries, moved from ARIA_MCP_SPEC.md on 2026-11-11

### 12.1.0 -- 2026-11-10

agent-a6b5cf1bfdf4a99b4 (AriaMcpKit)

Added: fn new_sqlite_for_maintenance_with_report_at (packages/kits/AriaMcpKit/rust/src/estate_registry.rs).

### 12.0.1 -- 2026-11-09

12.0.1 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).
PATCH (VERSIONING § 3.3): the version aligns with ARIA_MCP_INTERFACE 12.0.1,
whose § 5.2 `moot_recall_connected` entry states that with `wing` omitted the
walk follows the whole estate's tunnels under the same sensitivity ceiling
(S-446). The specification text is unchanged.

### 12.0.0 -- 2026-11-03

12.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5). It follows 11.1.0. The 10.0.0 entry of 2026-11-01 is the published
10.0.0 and stays as history.

MAJOR class (VERSIONING § 3.3): ruling R-301 redefines an existing requirement.
Serve mounts open one by one, each with its own checks. A mount that fails is
reported on stderr and skipped, without blocking the remaining mounts, closing
other mounts or the default estate, or changing the process exit; the default
estate must still open, otherwise exit 1. Until now a mount whose estate UUID or
SQLite directory repeated the default's or another mount's, and in Rust a mount
whose open failed, stopped the serve with status 1.

Sections changed: § 7.3 (the format-stamp refusal on a mount's open skips the
mount), § 11.7 ("Refusals" is split into the configuration refusals that stay
fatal, the frozen posture, Swift's unreadable posture and the Rust stdio serve,
and a new "Skipped mounts" paragraph; the Rust SQLite-directory check compares
paths after symlinks are resolved; "Start failure" names the default estate's
open failure instead of a mount's; the Swift roster hand-off lists the mounts
not skipped), § 12.3 (a skipped mount is not listed).

The "Skipped mounts" paragraph (S-216, S-223): Rust also skips a mount whose
`estate.sqlite` is a served estate's file by identity (the same canonical path
or, on Unix, the same device and inode, either match counting; canonical path
only on Windows; no identity for a file that does not exist yet), after the
directory check and before it opens; a detected file repeat is skipped without
opening it. The Rust post-open UUID check is removed, the
coordinator's admission refusal being the open's error. The skip line starts
with the literal `mootx01 serve: ` in both ports, names a
recorded mount by its recorded name and ends with its unmount command, names a
command-line mount by its `--mount` argument (connection-string password
replaced by `***`) and ends by telling the operator to remove it; a mount both
recorded in the catalog's mount list and named by `--mount` (ruling via
Orc-Moot #3182) is named by its recorded name and ends with both removals, its
unmount command and the `--mount` argument, password replaced the same way;
both command-line provenances carry the host-supplied, unvalidated 1-based
position of their `--mount`, and the line shows every `--mount` argument as
`#<position> <masked argument>` so two that mask alike are told apart (ruling
Designer #3611, which also accepts the first-marker over-masking as the safe
side); orphaned
mounts stay the host's refusal. The redaction, one rule in both ports, keeps
the text through its earliest `=` or `://` and appends `***` in place of the
rest, always; text with neither marker, such as a plain catalog name, is
unchanged. Nothing after the first `=` or `://` survives, because every libpq
password follows one; over-masking is accepted (`host=h password=x` becomes
`host=***`, `postgres://u:pw@h/db` becomes `postgres://***`,
`/tmp/password=secret` becomes `/tmp/password=***`). Every mount now carries where it came from, so
the earlier open defect, no unmount hint on a Rust PostgreSQL mount's skip line,
is closed. The line also goes, unchanged, to a platform-log reporter (Rust: the
one the host installs; Swift: `mountSkipReporter`, by default the unified log
at warning level); the kit redacts no paths. New open defect, Rust: a mount
refused at admission for a repeated estate UUID has its `estate.sqlite` changed
inside `open_mount` before the refusal; the fix is GeniusLocusKit's
glk-duplicate-id-before-open, recorded in ARIA_MCP_INTERFACE.md § 17. § 11.7
"Port differences" names `MountProvenance`, `mountSkipReporter:`,
`install_mount_skip_reporter` and `redact_connection_password`.
§ 11.7 and § 7.3 (R-301, Orc-Moot #3763): a Rust SQLite mount whose `estate.json`
the manifest refresh would refuse is refused by a read-only check with the
refresh's own rule (`EstateCatalog::read_manifest`; in the encryption-pending
state `EstateOpenPosture::manifest_encryption_of`; nothing under the frozen
posture; an absent manifest is a first run and passes) before the open creates
the directory, the database or an identity key, and is skipped with the
refresh's text, its directory left as it was. New open defect, Rust: a mount
open that fails after the store is created (the store open, the estate-UUID
read-back, admission and a minted identity key, the wiring, the refresh's
posture recheck or its write) closes the estate but can leave the files it
created, the directory `sqlite_estate_path` creates among them; the fix is
GeniusLocusKit's check-only open (the K-742 `sqlite_file` classifier,
glk-duplicate-id-before-open), recorded in ARIA_MCP_INTERFACE.md § 17.
Catalog identity 1108f5e6 unchanged; no tool, schema or wire change.

Clarifications within 12.0.0: the duplicate-id gate (G2) is open, and the chain
that closes it is stated in the open-defect text above; the skip line's
reporter is a consuming-host obligation (a Warning-level reporter that applies
path redaction), not a kit default. File-repeat wording is limited to detected
identity matches (hard links require Unix device/inode support), and the G2
observation about other files is scoped to its copied-default fixture. No
requirement is added or removed by these clarifications.

### 11.1.0 -- 2026-11-02

11.1.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

MINOR class (VERSIONING § 1.2): § 8.10 adds the normative numeric conversion
rule for dataset predicate operands and numeric text (decision S-265). An
integer operand reaches the lower kit as an exact Int64, not through a double.
A nonfinite numeric string keeps its original text in both FLOAT-hinted and
unhinted conversion, and CSV inference types a column FLOAT only when every
nonempty sampled value parses finite. The INT-hint upper bound is exclusive at
2^63. No tool, schema, wire-format or catalog change; catalog identity 1108f5e6
unchanged.

### 11.0.0 -- 2026-11-01

11.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

MAJOR class (VERSIONING § 1.1): the public Swift
`AriaV2ArgumentDecoder.storageIdentitySpellings` and `matchingStorageIdentity`
functions are removed; callers use LocusKit's `LocusID` directly. The Rust
mutation authority returns stored id text and the lower accepts that text
(Interface § 15.2). § 7.1 states the shared lookup and stored-reference rule
for both ports, including fact sources, successor drawers and connection-map
next hops; § 12.4 states that review refuses every unresolvable endpoint,
missing included, without writing. Existing ids are not rewritten. No tool,
schema or wire-format change; catalog identity 1108f5e6 unchanged.

The successor lens carries the resolved anchor's stored text into CognitionKit
without replacing its recipe. § 7.1 names the fixed, non-retryable
`lens_unavailable` refusal for a failed anchor-identity read only; a missing
anchor retains caller-text traversal. Lens hydration expands shared spellings
before reading and uses the same first admitted stored copy in both ports;
fact-successor visibility gates the referenced copy before deduplication.

### 10.0.0 -- 2026-11-01

10.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

MAJOR class (VERSIONING § 3.3). Re-books the estate-selection contract recorded
under 9.0.15: § 6.6 selects the registered record when `--db <dir>/<name>` names
its directory, and attaches a transient record only when no registered record
owns that directory. This replaces the guarantee that every path attaches a
transient record, so integrations that require a transient estate must choose
a directory that names no registered estate. The 9.0.15 entry is retained as
history; its PATCH classification is superseded by this MAJOR classification.
This version correction introduces no further behaviour, wire, input, catalog
or digest change; catalog identity 1108f5e6 unchanged.

### 9.0.15 -- 2026-10-29

9.0.15 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). § 6.6 states the estate selection GeniusLocusKit
performs: `--db <dir>/<name>` selects the registered record whose directory that
path names (the canonical paths match), and only a path that no registered record
owns attaches a transient record at that directory, for this process only. The
section said every path attached a transient record. The posture rule is
unchanged: a registered record takes federation identity, its key store and
the charter drawers, and a transient record takes none of them. Documentation
of existing behaviour; no wire, input, catalog or digest change; catalog
identity 1108f5e6 unchanged. The 9.0.14 heading's date is corrected to
2026-10-29, the day that change was made.

### 9.0.14 -- 2026-10-29

9.0.14 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). § 7.3 names the recall lower-failure refusal
among the operational refusals: a lower read failure on any of the nine ordinary
recalls, a failed read of the displayed rows included, is `recall_unavailable`,
"The requested recall or lens operation is unavailable in the selected
estate.", retryable false, never an empty success and never an argument fault;
Interface 9.0.14 states it in each recall's Errors entry. Rust now matches Swift
(its text and retryable differed; precise, scoped, temporal, shaped, distilled
and walk read the estate before some runner-stage argument checks, which now all
come first; connected and scoped dropped rows whose read failed). No tool,
schema or argument change; catalog identity 1108f5e6 unchanged.

### 9.0.13 -- 2026-10-28

9.0.13 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). § 11.6 states what a failed stats-store read does
(S-197, S-205): an opened store whose monitoring flag cannot be read is not wired and
the resident runs with telemetry off, and the reads behind the governor's topology
duty and `moot_monitoring_status` keep their fallbacks (no snapshot, recompute, gate
open, monitoring unavailable) with the failure logged. Both ports. Rust now matches
Swift on the unwired store (it wired telemetry with monitoring off); a vault import whose dataset signatures fail carries a
"signatures pending" warning in Rust as in Swift. No wire, tool or schema change;
catalog identity 1108f5e6 unchanged.

### 9.0.12 -- 2026-10-28

9.0.12 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Document-only: the 9.0.11 entry states the class of
9.0.10 as a fact, and the conditional MINOR sentence is removed from the 9.0.9 and
9.0.8 entries (K-754); the class of each is PATCH. No section, behavior, wire, tool
or schema change; catalog identity 1108f5e6 unchanged.

### 9.0.11 -- 2026-10-28

9.0.11 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Document-only: the 9.0.10 entry no longer carries
its conditional MINOR sentence; the class of 9.0.10 is PATCH (K-749). No
section, behavior, wire, tool or schema change; catalog identity 1108f5e6
unchanged.

### 9.0.10 -- 2026-10-28

9.0.10 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). S-206 completes the posture rule of S-203 for
the case S-203 left open: a plaintext request on an absent or zero-byte SQLite
file with something at the sibling `db.key` is refused before anything is
written, with a fourth typed refusal, P4. Such a request used to proceed, and the
manifest then recorded Plaintext over a file PersistenceKit had keyed. That open
defect, recorded in Interface § 17, is closed; an operator whose request was
plaintext over a key now gets P4 where the open used to proceed. The manifest
refresh also reruns the posture check immediately before it writes `estate.json`,
above the frozen skip, so a posture change between the first check and the write
is refused the same way and leaves the manifest unwritten.

F2 (Orc-Moot ruling 12:55, Designer) restates the P1 and P3 texts, which Interface
§ 2.8 carries. P1 ends "if the file is encrypted, request the encrypted posture."
P3 says a mount does not create keys and names `mootx01 db create` as the way the
owner creates the estate and its key. The P2 and P4 texts are unchanged.

S-208 (Designer-Moot, 2026-10-28) settles R-32's encryption-pending state: a
plaintext SQLite file with anything at `db.key` beside it. An encrypted request
and a plaintext request both open it as plaintext, and the host prints R-32's
notice. A P2 refusal now applies only when no key is beside the file: an encrypted request on a
plaintext SQLite file is refused only when no `db.key` is beside it, so the
9.0.9 refusal narrows in that state. No open in that state changes the encryption
`estate.json` declares: the refresh keeps it, rewrites the other fields as for any
open, and writes nothing when there is no `estate.json`.

The class is PATCH because the contract already required the manifest never to be
rewritten to a posture the file does not have, and the refusal enforces it; the
encryption-pending exception rewrites no posture and keeps the declaration already
there. No capability is added. Sections changed: § 6.6 (one clause naming the
encryption-pending exception), § 7.3 (the admitted and refused cases, the refusal
count, the order sentence, the pending exception and the recheck). § 11.7 already states a posture
refusal without naming the admitted cases, so it is unchanged. Rust only; the
Swift opens are the host's. Catalog identity 1108f5e6 unchanged; no wire, tool or
schema change.

### 9.0.9 -- 2026-10-28

9.0.9 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The Rust serve open and mount open of a SQLite
estate compare the at-rest posture the request declares (plaintext or encrypted)
with the estate file before anything else in the open, and refuse a
contradiction with one of three typed refusals. S-203 is the ruling; it
implements the existing rule of S-172 part 2 that an existing estate's posture
is recorded as it is, so the estate manifest is never rewritten to a posture the
file does not have. The posture refusal wins over the format-stamp refusal: a
posture-mismatched file with an older or no stamp gets the posture refusal,
because a caller whose request contradicts the file must learn that its request
was wrong rather than be sent to `mootx01 upgrade`. The class is PATCH because
the contract already required an existing estate to keep its posture and the
refusal enforces it; no capability is added. Sections changed: § 6.6 (the serve
and mount opens refuse a contradicting at-rest posture; the term is set apart
from the estate posture), § 7.3 (the posture check and its order against the
stamp check; qualifiers on the absent-file and frozen-admit rules), § 11.7 (a
mount open refused for its posture stops the serve, exit 1). Rust only; the
Swift opens are the host's. One open defect is recorded in Interface § 17: a
plaintext request on an absent path or a zero-length file with something at the
sibling `db.key` path proceeds, and the manifest then records Plaintext over a
keyed file. Catalog identity 1108f5e6 unchanged; no wire, tool or schema change.

### 9.0.8 -- 2026-10-28

9.0.8 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). A correction to the
frozen-open wording and a stated refusal the contract already owes: R-287 item 1
and S-186 item 5 require the format check before the open converts or serves the
estate, and S-189 settles the refusal as the open's error text. The check is GeniusLocusKit's `EstateFormatStore::require_current`.
The Rust serve open, mount open and `register_sqlite` run it, frozen or not. It
refuses an existing non-empty file whose `glk_estate_format` stamp is absent, older or
newer. The refusal writes no stamp, runs no normalization or migration chain and records
no parked error, so the estate's contents and stamp are unchanged; the check's own
storage close may checkpoint WAL frames a writer that exited uncleanly already
committed, which is engine behaviour and not a conversion (S-125 item 3). Rust only in this revision; the divergence is
an open defect in Interface § 17. The PATCH class is chosen because the code's
behaviour was the defect: a serve admitted a non-current estate, and the contract
already said it must not. The refusal is not a new capability, and the consumer's
action for an absent or older stamp is the existing `mootx01 upgrade` vehicle, which
that refusal names. Sections
changed: § 6.6 (contrast with the maintenance open), § 7.3 (stamp gate, zero-byte
rule for new estates, frozen admit only on a current stamp), § 11.7 (a mount open
failure in Rust stops the serve, exit 1). Catalog identity 1108f5e6 unchanged; no
wire, tool or schema change.

### 9.0.7 -- 2026-10-25

9.0.7 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Clarifies kit scope and maintenance wording
without changing behavior, product terminology, request-clock requirements,
retired-step history or catalog identities.

### 9.0.6 -- 2026-10-25

9.0.6 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). Wording only. Team-role attributions and
branch-workflow references are removed from the prose. Review-round and ruling
citations keep their R-, K- and F- identifiers and their numbered findings and
conditions; historical statements keep their meaning, including the unresolved
question under R-159 item 4 (the Interface). No behavior, contract, input,
schema, catalog or digest text changes.

### 9.0.5 -- 2026-10-25

9.0.5 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). A correction to the Rust port's reading of a
stored Drawer instant. The stored instant is a millisecond stamp in both ports
(§ 6.1). The Rust port's renderings of it, which cover the memory get, list
and search rows, the recall, lens, similar-recall, transcript-recall,
contradiction and compact-memory rows, and the anchored fact source fields
`source_filed_at` and `source_event_time`, chose the unit by magnitude: a
stored value whose absolute value was below 1e11 was read as seconds. A valid
millisecond stamp near the epoch therefore rendered at the wrong instant
(1000 ms as `00:16:40Z`, not `1970-01-01T00:00:01Z`), and a negative stamp near
the epoch was misread the same way. Those renderings now read the stored value
as milliseconds only, as the Swift port does, and no magnitude test selects a
unit. The six-field rule of § 6.1 is not extended to other rows.

The caller accept set (ARIA_MCP_INTERFACE.md § 16.1) is unchanged. No stored
record is converted, and no upgrade step, estate scan or compatibility read is
added. The disposition of rows written before this change is an operator
matter under ruling R286; this release makes no claim about any estate. No
input, refusal, catalog, schema or capability digest change; catalog identity
1108f5e6 unchanged.

### 9.0.4 -- 2026-10-25

9.0.4 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

PATCH class (VERSIONING § 3.3). The success data of `moot_propose_contradictions`
is the released catalog shape in both ports: `analysis_ref`, `expires_at` and
`candidates`. The Swift port returned a bare per-candidate array under `results`;
that key is removed. § 9.4 states the result contract: the expiry is the hunt's
cached expiry, not a fresh one, and candidates keep the request order. No input,
admission, refusal, catalog, schema or capability digest change; catalog identity
1108f5e6 unchanged.

### 9.0.3 -- 2026-10-25

9.0.3 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

Documentation correction, PATCH class (VERSIONING § 3.3). Three statements are clarified; no behavior,
schema, catalog, capability digest or input changes. (1) The ordinary fact
search and fact timeline are stated as filing-time ascending, oldest first, in
§ 8.5, § 9.1 and the S4 row of § 8.5's shape table. (2) The canonical query
branch of § 9.1 is qualified: its rows keep the query's stored-source-ID then
fact-ID order, which the ordinary filing-time statement does not cover. No
tie-break behavior is added. (3) § 14.2 states that the journal tools read and
write this server's own diary under the fixed agent `mcp-agent` in both ports,
with no caller-supplied identity and no all-agent read. Catalog identity
1108f5e6 and the capability digest do not move.

### 9.0.2 -- 2026-10-25

9.0.2 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

Output-instant form, S-86 under K-627. § 6.1 states that the six output instant
fields listed in ARIA_MCP_INTERFACE.md § 2.3 (fact, journal and contradiction fields)
are UTC whole seconds, `YYYY-MM-DDTHH:MM:SSZ`, rounded down from the stored
millisecond stamp. Swift already wrote this form for them. The Rust port wrote a
`.mmm` fraction for a nonzero remainder; that fraction is removed, so both ports
write the same text for these fields. Field names and shapes do not change. Stored millisecond stamps
and the caller-input accept set (ARIA_MCP_INTERFACE.md § 16.1) do not change. No
record is converted: older-version repair belongs only in `mootx01 upgrade`, and no
compatibility handling is added. Catalog identity 1108f5e6 and the capability digest
do not move.

### 9.0.1 -- 2026-10-25

9.0.1 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

Documentation only: no wire, catalog or behaviour change. K-580 is closed by S-68:
NeuronKit's Rust governor now writes and loads the topology snapshot and its
fingerprint under the uppercase hyphenated estate id, as the Swift governor does.
The open-defect text is removed from § 12.2. A row a Rust host wrote under the
lowercase id is not read and is not re-keyed: S-68, as amended on 2026-10-25, retires
the `mootx01 upgrade` re-key step, so that step is not required and the map re-folds once from
the next uppercase snapshot. No read checks both cases. The 8.2.1 entry stays as
history; the open defect it records is closed here. Catalog identity 1108f5e6 and the
capability digest do not move.

### 9.0.0 -- 2026-10-25

9.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).
A major version because the public `AriaV2GeniusLocusRecallLensAuthority` initializer
requires `referenceExpansionLimits:` after `now:`, so constructing clients must
supply their resolved bounds.

The distilled-recall contract records that the dispatcher's settings-built or injected
limits and existing request instant reach CognitionKit's `DistilledRecall.Input` in
Swift, and are passed as runner arguments in Rust. The first-party constructing
surface supplies its resolved limits and request instant under the same rule. The
intent-span converter does not read the bounds; the deterministic reply is unchanged.
No wire, catalog or capability-digest change.

### 8.3.0 -- 2026-10-24

8.3.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

The implementation interface gains host-injectable reference-expansion limits
(Interface § 14.1, § 14.2.1 and § 14.4). Swift `ToolDispatcher` and
`FirstPartyProviderExecutor` load the user's settings once at construction unless
an override is supplied; the Rust `Dispatcher::new` does the same and its builder
can override the value. Dispatcher copies and the typed memory service retain the
resolved limits, which are passed to ContextDistillLib's required initializer.
The intent-span recall renderer does not read these limits, so its output is
unchanged. No wire, catalog or capability-digest change.

### 8.2.1 -- 2026-10-24

8.2.1 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

Documentation only: no wire, catalog or behaviour change. § 12.2 states the
topology snapshot key rule. The snapshot and its fingerprint are stored and read
under the estate id in uppercase hyphenated form, `GET /api/graph` reads the default
estate's snapshot under that key, and a row stored under another case is not read.
The Rust governor's lowercase write is recorded as open defect `BUG K-580` (§ 12.2),
not as a shipped behaviour. Catalog identity 1108f5e6 and the capability digest do
not move.

### 8.2.0 -- 2026-10-23

8.2.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

db-create-cleanup-parity-2 (AriaMcpKit share, on GeniusLocusKit's R-217 / R-219
surface). § 11.7 states that an in-memory estate a Rust host adds with
`EstateRegistry::register_inmemory_with` (Interface § 14.2.1) is entered in the
registry's estate map (`extras`) without lifting the default-estate gate: a direct
`estate_id` naming it is refused like any foreign estate (§ 7.3). The selected surface
reaches it only as the `comparison_estate_id` of `moot_lens_overlap` and
`moot_lens_divergence`, and, when it is the only estate in `extras`, as the source
`moot_federated_recall` reads under a grant it has issued to the default estate. The
`EstateOpening` it is given decides whether it federates and whether its charter drawers
are seeded. § 11.7 also states that registration does not make an estate addressable
through `estate_id`, and that in Rust a mounted estate takes neither role. The function
replaces `register_inmemory_federating`, a draft that no document listed. The Rust
registry's coordinators now carry an identity folder under the product configuration
directory, so a federating open of a durable estate no longer fails with
`IdentityFolderRequired`: GeniusLocusKit's three-argument `issue_grant` signs with the
estate's own identity. Swift has no twin, because it has no
`EstateRegistry`. No wire or catalog change: the catalog identity 1108f5e6 and the
capability digest do not move. § 6.6 now names the Rust identity key file: a durable
federating estate keeps its Ed25519 seed as `<estate uuid>.key` in the identity folder
under the product configuration directory, where Swift uses the platform Keychain.

### 8.1.0 -- 2026-10-23

8.1.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5).

onnx-runtime-load (R-140 G-1 (a)). The `recall_compression.ort_library` setting names
the process's ONNX Runtime library for every ONNX model, not only recall compression.
§ 8.0.1 states the setting and its profile rule. § 11.7 states that the serve records
it before it opens the served estate, on both transports, and the one-shot dream
runner before it opens its estate, and that each estate host records it again at
launch, after the open and before the learned scorers. The Rust function
`configure_onnx_runtime_from_settings` carries it (Interface § 14.2.1). Swift has no
twin, because OnnxRuntimeLib is Rust-only. No wire or catalog change: the catalog
identity 1108f5e6 and the capability digest do not move.

### 8.0.0 -- 2026-10-22

8.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md (VERSIONING § 5,
R-2). A MAJOR version under R-201 rule 3: four shipped public Rust names are
removed: `dataset_tools::DATASET_TOOL_NAMES`,
`dataset_tools::is_dataset_tool`, `dataset_tools::dispatch` and
`tool_list::accepted_arg_keys`. The rulings R-166, R-168 and R-178 remain:
this change adds requirement text to § 7.3 (the memory tools' foreign-estate
refusal, K-302; the foreign-estate refusal of `moot_memory_list`,
`moot_hunt_contradictions` and `moot_propose_contradictions`, R-238 item 1,
K-303 and K-304), labels open defects in §§ 8, 8.4 and 8.10, records the
echo_query build (R-181, K-193), and states the subject contract below, with
the § 8.3 count clause, dropped as R-238 item 4 rules (K-305), and the
set_subject trim order, which R-238 item 5 rules (K-306). No other specified text
is removed.

Live reply coverage (R-168, R-178; R-181). The shared fixture
`Tests/Conformance/aria_v2_live_reply_text_parity.json` remains version 1 and
contains 65 cases across 29 tools: the original 50 cases for 26 tools plus
15 echo-query cases for `moot_recall_distilled`, `moot_recall_vague` and
`moot_recall_walk`. Both ports compare the complete `content[0].text` string
with the fixture, including every line, not just its opening line. The fixture
is not a golden for the complete structured result.

The original 50 cases have mixed routes, not uniform admission/egress coverage.
In Swift, 31 call production services with fake lower backends/providers,
three vault-job cases call the production authority with a real in-memory job
registry, and 16 call `ToolDispatcher.dispatch` directly. In Rust, 36 run
through live `tools/call`, eight memory-get cases call the production runner
with a fake memory service, and three vault-job cases and three orchestration
cases call the private formatter/renderer directly (`rust/src/surface.rs`,
module `live_reply_text_parity_private_tests`); the orchestration cases use
a hard-coded estate id. The synchronous Rust vault ledger cannot produce
running or failed vault jobs.

The 15 added echo cases run through live `tools/call` in both ports, with five
variants per recall: absent, false, true, mixed CR/LF/CRLF, and surrounding
whitespace. They pin the complete first text item, including the echo line and
any savings or hint lines, on empty in-memory estates. Separate paired tests
(`Tests/AriaMCPTests/EchoQueryTests.swift`, `rust/tests/echo_query_tests.rs`)
compare the complete result values for false versus absent; for true, they
check line 2, restore the default text by removing that line, and compare the
complete result with the default, including `structuredContent` and its text
mirror. These are within-port result-value comparisons, not shared structured
result goldens or serialized transport-envelope checks. The echo cases do not
exercise populated recalls or the transport loops.

§ 7.3 (R-166 item 1): "invalid parameters" are what the shared argument decoder
rejects. A runner's own check after decode is an `isError` `invalid_argument`
refusal, retryable false, in both ports, with one exception. A foreign `estate_id`
on one of the 23 lenses of Interface § 8 is an `isError` `lens_unavailable`
refusal, retryable false, with the text "The requested estate is not available to
this caller." A foreign `estate_id` on the nine ordinary recalls, on
`moot_memory_search`, `moot_memory_get`, `moot_file_memory`, `moot_memory_list`,
`moot_hunt_contradictions` and `moot_propose_contradictions` is an `isError`
`invalid_argument` refusal, retryable false, with the same text (K-302; K-303 and
K-304 for the last three, R-238 item 1). On the three memory tools the check runs
before any other refusal, the sensitivity floor included. On `moot_memory_list`
and `moot_hunt_contradictions` it runs first after decode; on
`moot_propose_contradictions` it runs before the analysis-reference lookup. Before this change, Rust's common foreign-estate guard and
`moot_memory_search` refused with `estate_unavailable`. Rust now refuses the
23 lenses with `lens_unavailable`, and the nine ordinary recalls and the three
memory tools with `invalid_argument`, as Swift does. R-238 item 3 pins the three
foreign-estate cases of `moot_memory_list`, `moot_hunt_contradictions` and
`moot_propose_contradictions` in the shared refusal fixture, with a paired test per
port for each.

§ 8 and § 8.4 (R-168 item 1, R-178 item 2): the composer invariant carries the
open-defect labels BUG K-181 (S1), K-182 (S2 and S3), K-183 (S4), K-184 (S5),
K-185 (control lines) and K-186 (synthesis document). The sensitivity advisory
open defect carries BUG K-187, and its fix is a separate feature. These are
labels only.

§ 8.10 (R-168 item 1): the S6 tabular grammar carries BUG K-162, and the stats
mean and stddev promise stays open under the same label. The dataset Output
entries of the Interface cite the catalog output schema for their data keys
(R-168 item 3(b)).

Echo query (R-181, K-193). `echo_query` is built in both ports on
`moot_recall_distilled`, `moot_recall_vague` and `moot_recall_walk`, an optional
boolean with default false. With it true the text reply gains one line after its
first line, `query: ` followed by the query the recall ran with, and each CR, LF
or CRLF in that query becomes one space. Every other line and the structured
result are unchanged; absent or false gives the default reply. The Interface
entries of the three tools state the line.

Subject contract (R-166 items 3 and 4; K-307, K-179). The subject is 1 to 120 grapheme
clusters after trimming (§ 8.3). The moot_file_memory empty and oversize
refusals are decode-stage and count-free, as R-166 item 3 rules (ruled
2026-10-05). An empty subject, which both ports had refused with
`Argument 'subject' must not be empty.`, now gets the same wire as an oversize one
(K-307): a -32602 error at $.subject with `exceeds the subject length contract`.
moot_file_fact refuses an empty or oversize subject at decode too, as a -32602
error at $.subject; its isError form, which R-166 item 4 specifies, is BUG K-179:
an open contract mismatch, held (Interface § 17), and no fix is claimed for it.
R-238 item 4 (K-305) drops the § 8.3 count clause, so the moot_file_memory and
moot_file_fact refusals name no count, as R-166 items 3 and 4 rule. R-238 item 5
(K-306) trims first, as the following sentences say.
moot_update_memory (mutation set_subject) trims the value first, then checks the
emptiness and the 120-cluster bound on the trimmed value, in both ports; the
stored value is the trimmed one.

Public API. No catalog change; catalog identity 1108f5e6 unchanged. No public
signature is added, and the Swift port changes no public symbol. Four public
Rust items are removed: `dataset_tools::DATASET_TOOL_NAMES`,
`dataset_tools::is_dataset_tool`, `dataset_tools::dispatch` and
`tool_list::accepted_arg_keys`. The Rust public error enums `V2RecallLensError`
and `V2PreciseRecallFailure` keep their base variant sets.

### 7.0.0 -- 2026-10-21

7.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md. A MAJOR version
(VERSIONING.md §1.1), per ruling R-201 of 2026-10-21: both Rust
re-exports shipped, so a consumer that imports them must change its
code. No SPEC text changes.

### 6.2.2 -- 2026-10-21

6.2.2 is the kit version, shared with ARIA_MCP_INTERFACE.md. A patch version
(VERSIONING.md §3.3): no SPEC text changes and no new invariant. The contract
already treats a present argument of the wrong JSON type, `null` included, as
invalid parameters (§ 7.2; `-32602`, § 12.4), which covers a present wrong-typed
`estateID`; INTERFACE § 4.2 now names its exact text and its no-`data` shape in
both ports (K-110).

### 6.2.1 -- 2026-10-21

6.2.1 is the kit version, shared with ARIA_MCP_INTERFACE.md. A patch version
(VERSIONING.md §3.3): no SPEC text changes; INTERFACE § 15.2 names the two
Rust re-exports `INSTALL_KEY_FILE` and `estate_migration` (K-156).

### 6.2.0 -- 2026-10-20

6.2.0 is the kit version, shared with ARIA_MCP_INTERFACE.md. A minor version
(rule R-159): the change restores § 7.1, § 7.2 and § 7.3 for the opt-in `memory`
adapter and adds contract text; no public name is removed or renamed.

§ 12.4: the sentence that made a storage failure (reading the wing, filing or
withdrawing) an internal error departing from § 7.3 is removed. A storage
failure is an unexpected runner failure under § 7.3 in both ports: an
`isError: true` result with a fixed text, the underlying error on stderr only.
An argument present with the wrong JSON type (`null` included) and an
`estateID` that names another estate are invalid parameters in both ports,
with the path guard; text operations work on Unicode scalars and split lines on
U+000A exactly. ARIA_MCP_INTERFACE.md § 4.2 carries the texts, the path-guard
error objects, the wrong-type rule, the check order, the text rule and the
insert rule.

Rule R-162, which amends R-159 and rides in this version. § 12.4: a memory file
is never empty; a `create` with empty `file_text` and a `str_replace` whose
result is empty are runner refusals (`isError: true`, nothing written), checked
at the size cap's point, so LocusKit's empty-content refusal is never reached
from the adapter; LocusKit's capture contract is unchanged. The adapter's
`estateID` check stays the shared resolver's (§ 7.1). ARIA_MCP_INTERFACE.md
§ 4.2 carries the refusal text.

ARIA_MCP_INTERFACE.md also carries, in this version, the whole-valued
`insert_line` rule (read under R-159 item 4), the direct-routing refusal that now names
`moot_federated_recall` in both ports (its old `moot_federated_search` text is
recorded in R-162's findings), and the `BUG K-108` label on the frozen
`--in-memory` divergence (R-159 item 10).

Correction to the 6.1.0 entry: it credited the storage-failure-as-internal-error
case to rule R-143, which says nothing about storage failures. That case had no
ruling; R-159 decides it, as above.

The `memory` tool is outside the v2 selected catalog; no catalog change, and the
catalog identity (1108f5e6) is unchanged.

### 6.1.1 -- 2026-10-20

6.1.1 is the kit version, shared with ARIA_MCP_INTERFACE.md. A patch version;
this document moves with the Interface and its body is unchanged.

ARIA_MCP_INTERFACE.md § 4.2: the Rust `memory` adapter prints a negative
`insert_line` as the signed value, as Swift does, closing the known divergence
in that refusal text recorded in 6.1.0; and every memory-tool write (`create`,
`str_replace`, `insert`, `rename`) files through the regular write mode in both
ports, so the drawer is ingested into the corpus and `moot_memory_search` finds
it once the estate's ingest drain has run. The `memory` tool is outside the v2
selected catalog; no wire, schema or catalog change, and the catalog identity
(1108f5e6) is unchanged.

### 6.1.0 -- 2026-10-20

6.1.0 is the kit version, shared with ARIA_MCP_INTERFACE.md. A minor version:
the change adds contract text for the opt-in `memory` adapter and takes nothing
away, and a client that follows Anthropic's memory_20250818 contract needs no
change.

§ 12.4 states the adapter's read posture: it sees only drawers that are not
tombstoned, are in raw lifecycle states 0 to 3 (active, pending, contested,
accepted) and carry adjective sensitivity `normal` or `elevated`; a superseded
drawer (16), every other state and a `restricted` or `secret` drawer are hidden
and answer as an absent path. It also places the adapter under § 7.3 (rule
R-143): every runner refusal is `isError: true` with its text unchanged, the
path guard is invalid parameters, and a storage failure (reading, filing or
withdrawing) is an internal error, in both ports. ARIA_MCP_INTERFACE.md § 4.2
carries the argument table, the refusal texts, the path rule, the 102,400-byte
cap on `create`, `str_replace` and `insert`, and the `view_range` rule and
schema.

The `memory` tool is outside the v2 selected catalog; no catalog change, and the
catalog identity (1108f5e6) is unchanged.

### 6.0.2 -- 2026-10-20

6.0.2 is the kit version, shared with ARIA_MCP_INTERFACE.md.

Both ports now hand the dispatch instant to every request-path recipe this kit
calls (rule R-139). Swift: `WalkRecall` (`moot_recall_walk`) takes the request
`now` the selected recall authority carries, instead of reading the wall clock.
Rust: the `V2OrchestrationProvider` methods `synthesize`, `run_migration`,
`confirm_migration` and `federated_search` each take the dispatch instant as a
last parameter, `now_millis: i64` (Unix epoch milliseconds), so
`moot_synthesize`, `moot_migration_run`, `moot_migration_confirm` and
`moot_federated_recall` read the dispatch instant, not the wall clock, in Rust as
in Swift.

ARIA_MCP_INTERFACE.md § 14.3 and § 15.2 now list the public surface this
touches: the Swift `AriaV2GeniusLocusRecallLensAuthority.init(kit:handle:authorizationFilter:now:)`,
whose `now` (the request instant) is required; the Rust
`aria_mcp::v2::dream::mint_session_id() -> String`, which mints the `moot_dream`
session id, a fresh lowercase hyphenated 8-4-4-4-12 UUID per call (R-149); and
the Rust `V2OrchestrationProvider` trait with its `now_millis` parameter.

6.0.0 entry corrected: it said the dispatch `now` reaches `Bias.run`,
`GroundedSynthesis.Input`, `ShapedRecall.Input` and `runAssisted`. On the
`ShapedRecall` signal path and on `runAssisted` the `now` is accepted and never
read, so it reaches neither in any observable way; `ShapedRecall` reads it only
on its `session_hybrid` preset, where NeuronKit stamps recall telemetry. It
reaches `GroundedSynthesis`, `Bias.run` and, from 6.0.2, `WalkRecall`; in Rust it
reached `GroundedSynthesis` only from 6.0.2, when the orchestration provider took
`now_millis`. The 6.0.0 text is amended in place to say this and points here.

No wire, schema or catalog change; the catalog identity (1108f5e6) is unchanged.

### 6.0.1 -- 2026-10-20

References to the archived proposal no longer name a private file; no behaviour or contract change.

### 6.0.0 -- 2026-10-19

6.0.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

Why this is a major: the 5.55.0 change to the `serve` parameter of
`AriaResident.runResidentDaemon` is breaking for any caller that passed a
closure with no parameter, so it needed a major bump, not a minor (K-58;
VERSIONING.md 1.4). 6.0.0 carries that correction.

This request, both ports (rule R-139): the AriaMcpKit callers of NeuronKit and
CognitionKit pass a caller-supplied `now` and a dream session id. The `now` is
the bench clock, read once per request, on the dispatch path, and the first-party
provider executor's wall clock, read once per call, on the Swift first-party
provider path; it reaches `Bias.run` and
`GroundedSynthesis.Input` (in Rust, `GroundedSynthesis` only from 6.0.2); it is
passed to, but not read on, the `ShapedRecall.Input` signal path and
`runAssisted` (corrected in 6.0.2); the selected recall authority carries it
from its construction. `moot_dream` mints
one lowercase hyphenated session id per call at admission and passes it to
`DreamingDaemon.triggerDreamingCycle(now:sessionID:)`. The Rust `moot_dream`
mints it with `Uuid::new_v4().hyphenated()`, the same lowercase 8-4-4-4-12 form
as Swift. No wire or catalog change; the catalog identity (1108f5e6) is
unchanged.

### 5.55.0 -- 2026-10-19

5.55.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 14.2.1 port differences gain the roster hand-off: Swift's `runResidentDaemon`
passes the host roster to its `serve` closure (ruling R-124; R-130). No wire,
catalog or Rust change.

### 5.54.1 -- 2026-10-19

5.54.1 is the kit version, shared with ARIA_MCP_INTERFACE.md. No change to this
document: the Interface drops an EE-only tool path from a changelog entry
(ruling R-137).

### 5.54.0 -- 2026-10-19

5.54.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 7.3 changes, both ports (ruling R-115; CognitionKit K-1 and K-9). The migration
run marks each disqualified branch and never promotes or discards one; a
disqualified candidate stays Active, and counts against the 64-active-branch cap,
until a confirmation releases it. `moot_migration_confirm` takes an optional
winner. With a winner it promotes that branch and then discards the listed ids;
with none it is discard-only, promotes nothing, and requires a non-empty
`discard_branch_ids`, a rule enforced at argument decode (Interface § 9). § 7.3
splits the confirmation refusals: a winner that is unknown, disqualified or
terminal is the fixed message with `retryable: true`, while a listed discard id
that CognitionKit refuses carries CognitionKit's action text as the message with
`retryable: false`, a deliberate exception to the fixed-message rule. The catalog
changes and its identity moves from
deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf to
1108f5e64451bba24555d7cca57916867b0c4b3c673e2445f8f9477bd0d95841. The registry
artifact `Registry/aria-v2-selected-release.json`, both capability digest tests
and the conformance fixtures of this kit carry it. The embedded installer bundles
and the plugin fixtures outside this kit still carry the old identity; their
maintenance is outside this kit.

### 5.53.1 -- 2026-10-19

5.53.1 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 8.5 changes. The memory list is ordered newest event first. Each row's event
time is compared at the whole millisecond the estate stores for it, and rows whose
event times fall in the same millisecond are ordered by memory_id bytes ascending. The order was
memory_id bytes ascending alone. The revision material's scope order token is now
`event_time_ms_desc_memory_id_bytes_asc`, so a cursor issued before this change is
refused as stale. No catalog change; the catalog identity does not move.

### 5.53.0 -- 2026-10-19

5.53.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 12.3 adds the first-party lane method `mootx01/host/hosted-estates`, which
serves the hosted-estate listing that `GET /api/admin/estates` serves, built by
the same listing function. § 13.2 records that the method is Swift only: the
Rust port hosts no first-party server (ruling R-130), so nothing is owed to
Rust. The method is not a catalog operation and not a provider operation. The
catalog, its identity deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf,
the capability digest and the provider contract version 1.2.0 are unchanged.
`GET /api/admin/estates` is unchanged.

### 5.52.1 -- 2026-10-18

5.52.1 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 8.10 changes. The Swift S6 quoter, the vault and dataset CSV quoting, the line
splitting and the field trimming decide per Unicode scalar and match the Rust port
byte for byte. A vault CSV round-trip is lossless only for a value with no LF or CR
and no leading or trailing Unicode White_Space. No wire or catalog change; the
catalog identity does not move.

### 5.52.0 -- 2026-10-18

5.52.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 12.3 states the hosted-estate listing for both ports: the default estate first,
then the registered and hosted estates, deduplicated and sorted by UUID text, and
nothing else. Each entry carries a duty state, whose vocabulary and state machine
are in ARIA_MCP_INTERFACE.md § 14.2.1. An estate no longer open stays listed as
closed. The § 11.7 port difference for the admin listing and the Rust open defect
are removed. The wire change is one additive key, `dutyState`. The catalog is
unchanged and its identity stays deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf.

### 5.51.0 -- 2026-10-18

5.51.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 6.8 (new), § 12.4 and § 13.2: the stable first-party provider has an in-process
owner caller, the Swift `FirstPartyInProcessProvider` (ruling R-44). It passes the
same admission as the authenticated endpoint, each older admitted compatibility
tuple held to its own argument grammar, and keeps the no-grant recall authority, so
no sensitivity grant reaches it. It is not an MCP tool: `tools/list`, the selected
catalog and the capability digest do not change. § 13.2 records that it is Swift
only, with no Rust counterpart. No wire or catalog change.

### 5.50.0 -- 2026-10-18

5.50.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 3.1 states the exportable list selector on `moot_memory_list`, the second value
of its `filter` beside `missing_subject`. The selector lists only public drawers
and changes no row shape; any other filter value is refused. The catalog changes,
so its identity moves to deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf.

### 5.49.0 -- 2026-10-17

5.49.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 6.6 states the maintenance open that `mootx01 upgrade` runs: it never seeds the
default wings or minters, it reports the ids of the grants the offline migration
chain could not convert, and such a grant stays refused at read until its owner
re-issues it. The Rust port carries the report; the Swift upgrade reads the ids
from the GeniusLocusKit migration catalog. No catalog or wire change.

### 5.48.1 -- 2026-10-17

5.48.1 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 11.7: the unaddressability of mounted estates names `comparison_estate_id`
too. § 7.3 states that a comparison estate is a second estate the caller can read,
resolved only from the estates registered with the dispatcher; a mounted estate, an unregistered estate and
the serving estate's own id are each `lens_unavailable`. Before 5.48.1 the
Rust port compared against any open estate, mounts included, and the Swift
port refused every comparison id because its dispatcher never supplied the
registered estates to the lens; both ports now resolve from the registered
estates. No catalog or wire change.

### 5.48.0 -- 2026-10-17

5.48.0 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 11.7 (new): one estate host per served estate, the default included, with
caller and host ownership, the stop order and stop report, the worker stop
discipline, the mount refusals, the unaddressability of mounted estates, and the
port differences as the code has them. Rework: stop step 4 joins the stragglers
only for a stop that ended the estate, in both ports; a failed start stops the
host and the serve runs without it (Start failure); the Rust `brain_tick_ms`
knob is removed, and the governor pool override is the test seam, so the
topology-sink difference is gone and the straggler-join and start-failure
differences are now shared rules. § 6.6: a mounted estate is a launch-time
fact no wire argument names. § 12.3: the hosted-estate list includes mounts in
Swift; the Rust listing is an open defect (Interface § 17). No wire or catalog
change: ARIA is unchanged.

### 5.47.3 -- 2026-10-16

5.47.3 is the kit version, shared with ARIA_MCP_INTERFACE.md.

§ 7.3: a PostgreSQL open error from the Rust host never carries the connection string or any form of its password: as written, percent-decoded or percent-encoded, whether the password is URL userinfo, a URL query `password`, or a key=value `password`. The message identifies the server by its host, or by `configured` when no host can be read. The registry scrubs each open error where it returns, and the Rust serve open scrubs the startup error again before the host prints it.

### 5.47.2 -- 2026-10-16

§ 7.3: Swift `aria-mcp` now refuses a frozen PostgreSQL open too, so the
Swift open defect is closed; Swift `mootx01 serve` never opens PostgreSQL.
The refusal line is stated once, here, and both ports print it byte for byte:
Rust `FROZEN_POSTGRES_OPEN_REFUSED` now carries the `ARIA_MCP fatal: `
prefix and says "recall migrations", as the Swift line does.

### 5.47.1 -- 2026-10-15

§ 7.3: the reason a frozen PostgreSQL open is refused is restated. One
database holds one estate and an open reopens it; the open is refused because
it writes before it serves (schema, manifest defaults, estate migrations,
default encoder, charter wings), not because it cannot tell an existing estate
from a new one. The refusal itself is unchanged.

### 5.47.0 -- 2026-10-14

§ 7.3: the frozen posture never writes to the estate, on any backend or
transport. A frozen serve over HTTP is refused at startup in both hosts; a
frozen PostgreSQL open is refused before the store is built and before any
connection writes; a frozen SQLite open of a missing estate is refused before
the file is created, and the serve open creates no estate directory; a frozen
open of an existing SQLite estate leaves the estate manifest as found (no
refresh). Rust: both PostgreSQL entry points and the additional SQLite entry
point now apply these refusals, and the serve open skips the directory
creation and the manifest refresh under the frozen posture. The Swift hosts
do not refuse a frozen PostgreSQL open: recorded as an open defect.

### 5.46.2 -- 2026-10-14

Version set to the kit version, one number shared with ARIA_MCP_INTERFACE.md. No content change.

### 5.37.1 -- 2026-10-14

Corrections to match the code; no contract change. The selected catalog is 92
operations (85 with the vault off) in both ports. Front matter: the
DESIGN_CONSTRAINTS citation carries its path. § 6.2, § 6.3, § 11.1: the
resident's clock-reading loop is named as the autonomic governor's tick loop
(NeuronKit `AutonomicGovernor`); stdio does not run it. § 7.1: the common
estate argument is `estate_id`, which may name only the served estate.
§ 8: the decision-basis line naming an unpublished analysis is removed.
§ 8.3: the sscFacts column renders the drawer's stored value (`-` when absent
or withheld), no longer a stub. § 8.5.2: a ruling identifier is dropped from
the citation. § 12.4: the partial-erasure cross-reference is § 9.2. § 11.1 is headed "Governor tick
loop ownership". Documented behaviour the code lacks stays in the contract,
marked as an open defect: `teachme` (§ 7.1, § 10.1, § 10.2), the status
protocol block (§ 10.1), the sensitivity advisory, which no surface
carries (not the search or get description, not the estate-status body or
its orientation guide; § 8.4, § 12.4), and the `MOOTX01_MINERS` switch
(§ 8.9).

### 5.37.0 -- 2026-10-13

§ 12.4: the
daemon's grant authority is the live sensitivity unlock grant. The control endpoints act on the serving process's one
ledger, which on the community daemon is the ledger its authority reads, so `mootx01 unlock`/`lock` reach it (it
answered 404 before). An owner session's Community calls review up to the live grant and drop back to `.elevated`
at the first call after expiry; a restricted exportable-only session takes the lower of its `.elevated` cap and the
grant, so no grant lifts it. Stable-provider operations keep the no-grant policy.

### 5.36.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 5.36.1 -- 2026-10-13

Review round 4: § 12.4 states that a resolution after an older drawer was raised out of the caller's unlock answers
`refused` (`action-refused`), because the group no longer validates; 5.36.0 said `staleSession`.

### 5.36.0 -- 2026-10-13

Review round 3: § 12.4 community review sessions are kept per caller
unlock (dashboard, session, apply, reverse, resolve and complete), and the older-drawer skip is stated as the
concurrent-write case it is.

### 5.35.0 -- 2026-10-13

Coordinator correction: § 12.4 community duplicate resolution runs under
the caller's real unlock, not a fixed `.secret`. The verified dispatcher hands every community call the session's
recall policy restricted by the grant authority; the review session lists only drawers within it, and the
resolution skips and counts records outside it (`partiallyApplied.skippedCount`, `refused` `above-unlock`). A
restricted exportable-only session therefore reaches nothing above its unlock.

### 5.34.0 -- 2026-10-13

§ 9.2: the
`moot_erase_memory` `outcome` vocabulary is `tombstoned`, `tombstoned_partially` and `nothing_tombstoned` (a lone
target skipped above the unlock is `nothing_tombstoned`, never partial); the values replace `erased` and
`erased_partially` because the new value moves the capability digest anyway (catalog identity d46d21ee). The reply
text says "tombstoned". An exportable-only caller's non-public lineage sibling is skipped and counted in
`meta.skippedNotExportable`, never named (Swift; the Rust port has no exportable-only setting and reports 0).
§ 12.4: community duplicate resolution runs under the owner's `.secret` unlock, the unlock its session was built
under; `keptMemoryIDs` is unchanged.

### 5.33.0 -- 2026-10-13

Both ports. § 9.2
and § 12.4: `moot_erase_memory` follows Bob's sensitivity rule (LOCUSKIT_SPEC B-8c). It resolves the target by
identity only and passes the caller's unlock to the storage tombstone; a record above it is skipped and counted in
`meta.skippedAboveUnlock` beside `meta.tombstonedCount`, never a `memory_not_found` refusal and never named. A skip
makes the outcome `erased_partially`. The other write verbs keep the read path's gate. The data schema, and with it
the capability digest, is unchanged.

### 5.32.0 -- 2026-10-13

`moot_estate_status` reports where each loaded fact-chain model runs (INTERFACE
5.44.0): the `fact_models` array is always present, read from the process's record of its loads without loading a
model, so an operator sees a finder member, the judge or the Tiny off its preferred unit and why
(FACTEXTRACTIONKIT_SPEC § The compute ladder). Both ports.

### 5.31.3 -- 2026-10-12

§ 8.0.0a states the order of the room read the room
scope reads: event time, then content (UTF-8 bytes), then id, in both ports. Swift's
room read gains id as its last key, and both ports' id key folds case, so drawers
equal on event time and content come back in id order rather than insertion order.
Ids compare case-insensitively (ASCII lower case, then bytes) in both ports, because
Swift stores them upper case, Rust lower case, and one store can hold both. Ranking
is unchanged.

### 5.31.2 -- 2026-10-12

Combines the entries of two development lines (one to 5.31.1, the other to 5.23.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 5.23.0 -- 2026-10-10

§ 4.3: composed recall. `moot_recall_composed` names the operator for each step
(gather, sequence, select, return) with no presets, and holds five invariants
in both ports: gather never ranks, select never reorders by a score, bodies are
read once for what is returned, every score column is reported per unit, and a
missing slot, an unknown operator or a threshold on an unrequested column is
refused. `end_date` is the as-of bound.

### 5.22.0 -- 2026-10-09

§ 7.3: `gate_refused` for a lifecycle-gate refusal on every memory-mutation
operation, with the shared phrase table, both ports (the Rust v2 surface
answered `mutation_unavailable`). A committed mutation is never refused
because its derived centroid fold lost a race (GENIUSLOCUSKIT_SPEC 4.65.0).

### 5.21.0 -- 2026-10-09

§ 8.0.0a: `moot_recall_shaped` takes an optional `room` (a room name) that,
with `wing`, narrows the recall to that room on every path of the tool; `room`
without `wing` is invalid params. Both ports.

### 5.20.0 -- 2026-10-08

`moot_reindex` builds no wing LSA while wing LSA is switched off: `all` is the
lexicon pass alone, `dense` completes without touching a wing, and the
maintenance receipt carries `lsa_lane: "disabled"`. Both ports.

### 5.31.1 -- 2026-10-07
Scope of 5.31.0: the typed erase mapping is both ports; the
community duplicate-resolution outcomes (`partiallyApplied`, `refused` `ever-accepted`) are Swift only, the only port
with that tool. No behaviour change.

### 5.31.0 -- 2026-10-07
§ 12.4, both ports. The erase maps the
typed `VerbError.everAcceptedRefused` instead of matching the refusal's text; the wire text is unchanged. Community
duplicate resolution reports a resolution that kept a once-accepted drawer as `partiallyApplied` (with the kept ids),
and one that erased nothing as `refused` (`ever-accepted`), no longer `failed`. The catalog is unchanged.

### 5.30.0 -- 2026-10-07
Both ports. § 8.5.3: `moot_fact_quality_level_status`
(read, frozen read set, installer Allow) and `moot_fact_quality_level_set` (write, mutation, installer Ask, refused on a
frozen serve) over the served estate's `fact_extraction.level.<kind>` rows. The selected catalog is 91 operations (84
with the vault off); the v2 catalog identity moves to `cad5df36b1c0fada27cbc36f4e6b9b2ad152bfc8f7610726dedd02a80024c352`.

### 5.29.2 -- 2026-10-07
Review round 6. § 9.2 names every reason the substrate refuses a sibling.

### 5.29.1 -- 2026-10-07
Review round 1 (finding 2, conditions 1-2). The refusal names who must act, never the destroy; a gate
refusal of an update reaches a v2 caller as `gate_refused` in both ports.

### 5.29.0 -- 2026-10-07
§ 12.4, both ports. `moot_erase_memory` refuses a memory that
was ever accepted, after the sensitivity gate, with `gate_refused` naming the owner path. Leaving accepted (contest,
supersede, withdraw) does not open the erase. The accepted reject message drops contest. The catalog is unchanged.

### 5.19.0 -- 2026-10-07

`moot_reindex` (estate scope) starts the encode-missing sweep before the
derived-signal rebuild, and the rebuild skips wings whose lexicon is current
(GENIUSLOCUSKIT_SPEC 4.55.0). Both ports.

### 5.18.0 -- 2026-10-07

Data-mobility refusals: a storage failure that names no path, id or row
reaches the caller as `storage_busy` (write contention, `retryable: true`) or
`storage_unavailable` instead of `mobility_unavailable`, both ports; a
refused `moot_json_import` behind a busy estate used to read as an
unavailable operation while the server log said `transactionConflict`. The
import tail builds at most 16 wing lexicons inline and reports the rest owed
as `deferredToDrain` (GENIUSLOCUSKIT_SPEC 4.50.0).

### 5.28.0 -- 2026-10-06
§ 8.5.2: the key and turning the Jev judge on are CLI-only.
`moot_jev_judge_set` takes `judge` (`off` only) and `clear_key`; `judge: on` names the command to run, a `key`
argument is unknown and never echoed, and no catalog operation takes a key-shaped argument (tested in both ports).
The selected catalog stays 89 operations; the v2 catalog identity moves to
`222e75a9ada6ed8ac4ad9deb0ce5fc13b394ed5ff0d7cda59effea1271f215f8`.

### 5.27.1 -- 2026-10-06
§ 8.5.2 (F9): when a Jev judge change reaches a running server is stated exactly; the operations' text says so.

### 5.27.0 -- 2026-10-06
§ 8.5.2: `moot_jev_judge_status` (read, frozen read set, installer Allow) and
`moot_jev_judge_set` (write, mutation, installer Ask, refused on a frozen serve) over the served estate's Jev judge
rows; the key is never reported. The selected catalog is 89 operations (82 with the vault off); the v2 catalog
identity moves to `368c4d056083a6ea213b475bcd899ca6cd7334ab93039ce4fd858817d4f0c355`.

### 5.26.0 -- 2026-10-06

§ 8.5.1 recall settings: the status and set operations read and write the
served estate's preferences table, not the settings file; a set is refused, nothing written, while the other row is
refused.

### 5.25.0 -- 2026-10-06

§ Explicit dream reward window. The `moot_dream`
cycle reads recall traces over the daemon's window `[now - tickIntervalMs, now]` at the full millisecond in both
ports. Rust read the single whole-second instant `[now, now]`; Swift is unchanged.

### 5.17.0 -- 2026-10-06

Import tails never refuse after the rows are written: refused or failed derived signals are reported in `maintenance.owed_signals` with their cause, a tail that cannot run sets `maintenance.failure`, the call still returns its counts and id map, and every cause is written to stderr (INTERFACE 5.28.0). A data-mobility refusal logs its cause to stderr behind the fixed envelope.

### 5.24.0 -- 2026-10-05

§ 7.3. Every caller instant is read against the one accept set of Interface §16.1 in both ports, and every other spelling is refused: Swift no longer reads caller instants leniently through Foundation, and the lens instants and dream `now` join the set; `moot_recall_temporal` `from` / `to` are checked at the ARIA boundary. Declared keys match on UTF-8 bytes in both ports. Every v2 refusal carries `meta` (`build_id`, `capability_digest`, catalog `effect`, `completeness`) in both ports. The `moot_file_memory` subject-length refusal is one count-free form in both ports, so the wording exception is gone. A fault inside a nested `moot_migration_run` entry or plan names its full path.

### 5.23.0 -- 2026-10-05

§ 7.3: the catalog's `readOnlyHint` follows the mutation inventory, `true` exactly for the frozen read set and `false` for every refused tool, in both ports. `moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export` move from effect `read` to `write` (catalog, `meta.effect` and the output schema's `meta.effect` const), so every refused tool is typed `write` and the capability digest tracks the inventory. Catalog identity `bb884170…8ea1` (87 tools). Ruling R1 A: `data.path` is JSONPath in both ports; the open-ruling sentence is removed. An operation's own argument checks carry Swift's wording and order in both ports (dictionary walks excepted), except the open `moot_file_memory` subject-length refusal. A path to a member the caller named is never parsed as path syntax, and caller input quoted in an error message is capped.

### 5.22.0 -- 2026-10-05

§ 7.3: a frozen serve refuses exactly the mutation inventory's refused set, by tool name, never by typed effect, so `moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export` are refused on a frozen serve; the shared decoder's invalid-argument errors carry the same message, `allowed` and `correction` in both ports, with the top-level message being the data message; `data.path` is the one remaining difference (open ruling); an unknown tool is `Unknown tool: <name>` in both ports. `moot_propose_contradictions` is a mutation in both ports. The front-matter description gains its missing 5.19.0 and 5.20.0 summaries.

### 5.21.0 -- 2026-10-05

§ 8.5.1: each server recall setting has a status operation and a set operation on the monitoring pattern: `moot_recall_effort_status` / `moot_recall_effort_set` and `moot_recall_candidate_pick_status` / `moot_recall_candidate_pick_set`. A status takes no argument, is a pure read and is answered on a frozen serve; a set takes a required value, is a mutation and is refused on a frozen serve. The combined `moot_recall_effort` and `moot_recall_candidate_pick` are removed, with no alias.

### 5.20.0 -- 2026-10-04

§ 8.5.1: a refused settings file is never rewritten; show reports the persisted value when it differs from the value in force.

### 5.19.0 -- 2026-10-04

§ 8.5.1: the server recall settings (`recall.effort`, `recall.candidate_pick`) and the two operations that show and set them, `moot_recall_effort` and `moot_recall_candidate_pick`: a set persists and reports the read-back, a value outside the set is an invalid argument, both are mutations.

### 5.18.0 -- 2026-10-02

Combines the entries of two development lines (one to 5.17.0, the other to 5.16.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first. `moot_estate_status` reports both the fact confidence floor and where each encoder runs.

### 5.17.0 -- 2026-10-02

§ 6.1: both ports write the same number text in every reply byte, the Swift
port's `JSONSerialization` form (ARIA_MCP_INTERFACE.md § 2.3).

### 5.16.0 -- 2026-10-01

Combines the entries of two development lines (one to 5.15.1, the other to 5.15.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 5.15.1 -- 2026-10-01

Version bump for an edit made without one. The canonical-query window
change (documented first, made to hold through the dispatcher in both
ports by a later change) was appended to the 5.15.0 entry: a canonical
`moot_fact_search` / `moot_fact_timeline` query applies the `start_date` /
`end_date` event-time window (`FactQuery.eventAfter` / `eventBefore`) before
paging, bound to the cursor. No behavioural change in this version.

### 5.15.0 -- 2026-10-01

Combines the entries of two development lines (one to 5.9.0, the other to 5.14.0). A canonical fact search or timeline query applies the event-time window before paging, both ports. The two lines numbered some versions independently, so a version number can appear twice below.

The selected catalog carries both lines' added operations, `moot_recall_scoped` and `moot_review_fact`: 83 operations, 76 with the vault off.

### 5.9.0: 2026-09-30

§ 9.1 KGFact: review of provisional extracted facts (contract 2.0.0 C17), the
judge confidence, the estate confidence floor, the `provisional` row field,
the fact-search review filter and `moot_review_fact`.


### 5.16.0 -- 2026-10-02

`moot_estate_status` reports where each encoder runs (INTERFACE 5.26.0): the `encoders` array is always present, read from the registered seams without loading a model, so an operator sees a span encoder off the Neural Engine or a cross encoder not yet loaded on a frozen estate that has no encoder drain row. The derived-signal drain lanes `wing_lexicon`, `room_topics` and `lattice_score` are the duty queue's last census with its age, never a count taken by the status call: a status read on a 152,421-drawer estate spent over ten seconds loading every wing's and room's cohort (sampled 2026-10-02).

### 5.15.0 -- 2026-09-29

`moot_memory_search` accepts `formula` and `formula_params` (INTERFACE 5.25.0): the call names the Ranker formula (GENIUSLOCUSKIT SPEC 4.33.0's library) and its parameter overrides through a Shape that carries nothing else; the recall is otherwise the door's ordinary hybrid recall. Absent, nothing changes: the estate manifest's `recall_formula` and then the scoring strategy decide.

### 5.14.0 -- 2026-09-28

Combines the event-time line's entries (to 5.13.0) with the derived-signals line's entries (to 5.8.2). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 5.13.0 -- 2026-09-28

- Event-time window: `start_date` / `end_date` bound the event time of
  every row-returning operation's rows before selection, as a filter and
  never a weight; malformed or inverted bounds refuse. Both ports.

### 5.12.0 -- 2026-09-28

- Time contributes nothing to selection weight (ruling 2026-09-28): saved
  time is audit-only, event time is the only clock, and it orders a browse
  or filters a question, never scores one. Interface 5.19.0.

### 5.11.0 -- 2026-09-28

- Time is data on the row, never a weight (ruling 2026-09-28): every
  operation that returns memories the AI picks from carries the memory's
  event time on each row, so the AI makes every temporal judgement itself.
  Interface 5.18.0 lists the rows.

### 5.10.0 -- 2026-09-28

- Identity-scoped recall (§4.3): the cue reaches facts by fact vector and by
  fact BM25 rather than by subject substring, and the scope gains the
  memories that state those facts, so a read scoped by identity reaches the
  cards that say what the estate knows about the cue even when they never
  name it. Interface 5.16.0.

### 5.9.0 -- 2026-09-27

- Identity-scoped recall (§4.3): the cue's scope also holds the source
  memories of the facts whose subject carries the cue, so a read scoped by
  identity reaches the estate's distilled knowledge as well as its text.
  Interface 5.15.0.

### 5.8.2 -- 2026-09-28

Combines the entries of two development lines (one to 5.8.0, the other to 5.8.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 5.8.0 -- 2026-09-27

Identity-scoped recall (§4.3): `moot_recall_scoped` derives a drawer-id scope
from a cue (corpus hits plus tunnel far-ends) and recalls the question inside
it; both ports. Interface 5.14.0 carries the operation.


### 5.8.1: 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 5.8.0: 2026-09-26

Reconcile selected-signal and attributed-compression contracts with the other development line's synthesis scope and import/retrain ownership. Preserve both independently numbered 5.5.0 records below.

### 5.7.0 -- 2026-09-25

Import tails and the basis retrain: the import tools no longer retrain; the
resident queues the retrain-basis duty, a stdio serve leaves it to
`mootx01 drain` or `moot_reindex`. Both ports.

### 5.6.0 — 2026-09-23

Govern canonical fact enumeration/history, explicit lexicon query expansion and opt-in attributed recall compression. Preserve default recall.

### 5.5.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Define signal-only recall/discovery, authorization before ranking and selected-result composition.
Require full verbatim selected-source `bestSpan` after privacy projection,
an actual emitted-item count including zero, and the non-retryable
`recall_unavailable` refusal for lower failures; retain successful missing-provider
receipts and legacy previews.

**Other line (2026-09-23):**

§ 8.7: grounded synthesis takes the recall family's `wing` scope; whole estate by default, the named wing when present. Both ports.


### 5.3.0 -- 2026-09-17

§ 7.3 states the one-code-per-situation rule for operational refusals across the ports and the single input-class exception (a JSON seed file that fails to decode is `invalid_argument` with the bridge's message; an unresolved path is not).

### 5.2.0 -- 2026-09-16

The drain report carries each lane's `detail` and, for fact extraction, the `rejected` count, so a caller can see why a lane is owed and what the recipe settled by rejecting; the catalog identity changes accordingly (ruling 2026-09-16: shape changes are made now, before any artifact is built).

### 5.1.0 -- 2026-09-16

Require isolated, coalesced matrix refresh and accurate completion semantics.

### 5.0.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 4.5.0 -- 2026-09-14

`moot_recall_similar` joins the recall family (full entry in
`ARIA_MCP_INTERFACE.md` 4.6.0): the paraphrase door over the whole-record
LSA lane, nearest-first, no fusion and no rerank. It reads under § 12.4's
sensitivity ceiling like every other recall verb and reports withheld rows
under the § 4.2.0 modifier; no new behavioral invariant is introduced.

### 4.4.0 -- 2026-09-14

§ 8.3: the subject contract is stated as 120 grapheme clusters counted
identically at every cut in both ports. Swift counts clusters through
`String.count`; Rust counts them through `locus_kit::drawer_store::subject_length`.
A refusal reports the offending cluster count.

### 4.3.0 -- 2026-09-13

Added explicit memory-get Skim: authorized complete distillation followed by
source-order preview at a fixed 512 UTF-8 byte target. Documented the
`budgetHonored` and `complete` flags, the savings line, and exclusion of the
omitted tail.
No stored schema, ranking, or other hydration-depth behavior changes.

### 4.2.0 -- 2026-09-13

Added the default-off report_withheld modifier, conditional sensitivity-only meta
count, ranked topK keystones hydration definition, and unchanged-schema contract.

### 4.1.0 -- 2026-09-12

§ 12.4 gains the mutation-gate invariant. Every write verb that names a
memory (`moot_update_memory`, `moot_withdraw_memory`, `moot_erase_memory`,
`moot_confirm_memory`, `moot_move_memory`, `moot_link_memories`,
`moot_review_tunnel`) resolves its target through the read path's
sensitivity gate; an above-ceiling target is refused with the absent-id
envelope and nothing is written; `moot_link_memories` gates both endpoints;
`correct_sensitivity` may raise a readable row's tier and cannot reach an
unreadable one. Records behaviour shipped in both ports; no new argument.

### 4.0.0 -- 2026-09-11 (BREAKING)

The four work-packet operations (`moot_file_packet`, `moot_packet_get`,
`moot_packet_list`, `moot_packet_lineage`) are retired from the ARIA
surface. § 12.4's filing-floor rule no longer names `moot_file_packet`
among the verbs a sensitivity argument applies to. See
`ARIA_MCP_INTERFACE.md` § Changelog 4.0.0 for the full removed-operation
list and the new tool counts. Stored packet drawers already in an estate
are unaffected; no migration step is introduced.

### 3.6.3 -- 2026-09-09

§ 8 distilled recall paragraph: `returnedTokens` counts the distilled bodies only and the excluded row scaffolding fields are named; the cross-port identity is qualified by the Swift 50-row cap.

### 3.6.2 -- 2026-09-09

§ 8 distilled recall paragraph updated: the savings figure covers rows actually emitted after the row cap and privacy projection; a withheld body (restricted or secret provenance, or unavailable drawer) contributes to neither `originalTokens` nor `returnedTokens`. § 8.9 invariant bullet corrected to match: savings counts only emitted rows whose distilled body is present; withheld or unavailable rows contribute to neither side.

### 3.6.1 -- 2026-09-09

Extended § 8 distilled recall paragraph with the savings behavioral contract: original cost is the full bodies of returned records; returned cost is the distilled payload; both use the same named estimator; estimates are marked as such; growth is reported as an increase; no AI advertising instruction; skim is defined but absent until wired. Extended § 8.9 capability metadata list to include `distillation` (required on `moot_recall_distilled` only); added two invariant bullets: the savings block is present on every `moot_recall_distilled` result; savings counts only returned records.


### 3.6.0 -- 2026-09-09

moot_reclassify_fdc is a live v2 write path: the stub is replaced with the real classify-and-apply implementation; apply, mode, and limit arguments added; structuredContent.data carries the 18-field report; moot_estate_status data contract gains fdc_recalculation (current/missing/stale); the v1 InterfaceTools dispatch arm for moot_reclassify_fdc is retired.

### 3.5.2 -- 2026-09-09

§12.5 coaching triggers wired to the v2 surface: all six §12.5 triggers are now active on the v2 dispatch path; the v2 envelope gains a hint slot (new contract addition per ARIA_MCP_INTERFACE.md §3.10.2); estate-provisioned coaching_calls and sticky_enabled are applied on the first dispatch call of each session.

### 3.5.1 -- 2026-09-10

Front-matter description was missing a 3.4.0 entry (the description ran
3.3.0 straight to 3.5.0). Added, summarized from the 3.4.0 entry below. No
contract change.

### 3.5.0 -- 2026-09-09

Recorded four previously-undocumented operations now carrying full
`ARIA_MCP_INTERFACE.md` entries: `moot_memory_recall_transcript`,
`moot_propose_contradictions`, `moot_help`, and `moot_monitoring_set`. Each
operates under an existing behavioral contract in this document (recall,
contradiction resolution, discovery, and monitoring control respectively);
no new invariant is introduced.

### 3.4.0 -- 2026-09-09

v2 surface adoption: the v2 catalog is the only projected surface in both
ports. The git tag ARIAv1-Terminus marks the last commit that carried the v1
dispatch surface; behavioral contracts that referenced the v1 tool set are
superseded by their v2 equivalents in ARIA_MCP_INTERFACE.md §3.9.2.


### 3.3.0 -- 2026-09-08

New § 6.6 states estate selection as a launch-time fact and gives the record's
kind three consequences together: federation identity, identity key store, and
charter seeding. `--in-memory` resolves its catalog record first and then
serves it TRANSIENT whatever the record says, so a measurement run over an
in-memory estate sees no charter drawers. One rule across `aria-mcp` and
`mootx01 serve`, both ports. The former § 6.6 (authentication profile) is now
§ 6.7.

§ 8.3: the 120 of the subject-length contract is 120 Unicode scalars, the unit
both ports count and both `moot-bridge` ports cut a derived subject on.
Interface 3.8.0 carries the command line and the error text.

### 3.2.0 -- 2026-09-07

§ 12.4: the filing floor covers every filing verb. A verb with a
sensitivity argument (`moot_file_memory`, `moot_file_packet`) applies the
omitted-files-at-ceiling and lower-tier-refused rule; a verb whose contract
carries no argument (the `memory` adapter's `create`, `str_replace`,
`insert`) files at the higher of its own tier and the ceiling. Replies name
the tier while a grant is live; a drawer filed under a grant is hidden by
the read gate once the grant lifts. Interface 3.5.0 carries the argument,
reply and error text.

### 3.1.0 -- 2026-09-07

§ 12.4: a live sensitivity grant floors filings as well as lifting reads.
A filing verb that takes a sensitivity reads the same grant ledger the
recall verbs read; an omitted sensitivity files at the grant's tier, a
lower explicit tier is refused with the ceiling named, and the reply
names the tier applied. No change with no grant live. Interface 3.4.0
carries the `moot_file_memory` argument, reply and error text.

### 3.0.1 -- 2026-09-06

Description field corrected: the 2.5.0 sentence is restored so the field reads cumulatively through 3.0.0. No contract change.

### 3.0.0 -- 2026-09-06

Removed claims that adornment data remains queryable. Recorded removal of
the stored-distillation sweep services and the inline hydration contract.


### 2.5.0 -- 2026-09-05

Composer paragraph (§8) updated: active-adornment read
replaced with dark-switch notice. S3 hydration note (§8.6) updated: adornment
block absence noted, distillation inline via ContextDistiller. Synthesis note
(§8.7) updated: adornment projection replaced with dark-switch notice. §8.9
structured-results base row updated to six columns (id · subject · bestSpan ·
sscFacts · event_time · score · room); `adornment`/`adornments` invariant
replaced with dark-switch note. §13.3 conformance backlog updated: adornment-
column and distilled-recall-gate items recorded as resolved in schema 19.

### 2.4.0 -- 2026-09-05

S1/S2 row format updated (§8.3). The 7-column format (uuid ·
subject · firstSentence · SSC · adornment · eventTime · score) is replaced
by a 6-column format (uuid · subject · bestSpan · sscFacts · eventTime ·
score). Changes: (1) `firstSentence` renamed `bestSpan`: best content span
from the highest-ranked SpanRerankHit, falling back to the first body
sentence; (2) SSC column now carries the raw `sscFacts` string (e.g.
`kind: hobby, entity: painting`), stubbed as `-` until schema-19
drawer.sscFacts lands; (3) adornment column retired. `moot_distill` and
`moot_redistill` retired (§9.5 replaced). Callers must migrate to
`moot_recall_distilled`.

### 2.3.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 2.2.0 -- 2026-09-02

moot_redistill force-redistill contract. §9.5 added: behavioral
invariants for force-redistill (bypass convergence guard, sweep all active
items, reindex with `laneScope: .all` for BM25 trailer-token correctness,
idempotence contract). No change to §8 retrieval contract or §10 session
behavior.

### 2.1.0 -- 2026-08-26
Ladder merge. Two development lines each
minted entries in the 1.4x-1.5x range for unrelated changes while this
document was being reorganized to 2.x. The other line's entries are preserved
verbatim in the companion changelog under a repair heading; their
self-labels are historical text and do not index into this ladder.
No contract change in this entry.

The full entry ladder lives in
[ARIA_MCP_SPEC_CHANGELOG.md](ARIA_MCP_SPEC_CHANGELOG.md). Current entry:

### 2.0.1 -- 2026-08-26

Vocabulary: the § 8.3 fourth column's acronym is
now defined at its definition site, Semantic Search Candle (SSC).
Terminology only; no behavioral change; rendered payloads and the
structured `ssc` key are byte-identical.

### 2.0.0 -- 2026-08-25

Adopted consolidation (Bob approval 2026-08-25) replacing the 1.55.2
document body: Spec/Interface authority split; six-family external
language organization; § 8 retrieval contract (return-shape taxonomy
S1–S7, composer invariant, canonical seven-column candidate row with
fixed `-` absence columns, deviation-only control lines with absolute
trailing order, structured base-row-plus-extensions contract with the
machine-MUST/AI-MAY consumption rule, fact/edge/tabular semantics);
runtime-active zero/one/many adornment composition over LocusKit's
normalized adornment store; sensitivity-advisory relocation; the
known-gap category deleted (spec leads, code follows).
Drafting history (0.1.0–0.3.0): the archived proposed ARIA specification and interface pair.

Proposal-draft ladder (retained verbatim for the record):

### 0.3.0 -- 2026-08-25

Defined call-scoped result-composer lookup of the runtime-active minter set.
The fixed fifth candidate-row field now represents zero, one, or many active
adornments without adding columns; structured results preserve the ordered
minter-ID/text pairs. Synthesis uses the same active projection.

### 0.2.0 -- 2026-08-25

Post-review additions in this revision: the § 8 composer invariant (one
shared result composer per shape; tools supply data, never rendered
text), the absolute trailing-line order, and the degradation-line wording
broadened to match its predicate.

Integrated the decided retrieval return-shape contract
(RETRIEVAL_SHAPE_OPTIMIZATION_2026-08-25, register R1–R16, Bob-delegated
Fable+Codex agreement). § 8 rewritten: return-shape taxonomy (S1–S7);
canonical candidate row moves to a fixed seven-column model with `-`
absence placeholders; deviation-only control-line set with the exact
degradation predicate (connected recall carries structured per-result
provenance instead of a text line); ranking/ordering rules for unranked
surfaces (request-order batch get, filing-order enumerations); the
progressive-disclosure ladder; distilled recall loses its acknowledgment
ceremony; grounded synthesis loses its scaffold fields (patterns,
successRate, recommendations) and gains the composed-summary + candidate
form; structured results become a base-row-plus-extensions contract with
the machine-MUST/AI-MAY consumption rule; fact/edge/tabular shape
semantics; empty-result rule. Sensitivity advisory relocated from
search/get payloads to tool descriptions + estate-status orientation
(§ 12.4 updated). The "known gap" category is deleted (§ 2, § 13.3):
spec leads, code follows, deviations are conformance-backlog defects.

### 0.1.0 -- 2026-08-25

Created the proposed consolidated behavioral specification from the four ARIA
reference documents. Separated behavioral authority from wire/interface
authority, integrated the six-family taxonomy, isolated rationale and known
gaps, and retained the source documents unchanged.

## 13.0.0 -- 2026-11-11

- 2026-11-11 — agent-ab816b3a35cfa2cef (R-284 item 1): the AriaMcpKit Rust governor dreaming test (`dreaming_pump_writes_dreamed_tunnels_without_think`) asserts that the first tick writes the three co-recalled drawer pairs as exactly three dreamed tunnels, files no proposal, and emits no Think event on any estate tag.

## 13.1.0 -- 2026-11-11

- agent-ab5e586680463c6b0: Swift palace lower: a failed fact-vector pass returns the import report with maintenance.failure set to its cause, not a refusal
- 2026-11-11 — agent-ad687bf6dfe835b1d (R-284): moot_dream's result reports the dreamed tunnel pairs in both ports (dreamedTunnelPairs, required, in report order; proposalsEmitted stays and is always empty under REM-ALPHA). The v2 catalog identity moves to c11c53ae; the Rust runner's ALPHA line and DreamRunResult count dreamed pairs and suppressed duplicates. The Swift and Rust CLI operator lines still differ in wording (stderr; not in the wire contract).

## 14.0.0 -- 2026-11-12

- 2026-11-12 — agent-af2f17d829b7d432b (ARIA_MCP_SPEC § 2.8, § 14.2.1): the maintenance open and the SQLite and Postgres wire read no clock of their own; GeniusLocusKit's deferred room-rollup recovery reads the wall clock when merkle_rollup_pending is 1. SPEC, INTERFACE and the Rust doc comments say so; test fixture comments drop the claim that they never depend on the wall clock. Comment and doc lines only.

## 14.1.0 -- 2026-11-12

- 2026-11-12 — agent-a336d607024d511c1 (R-1, S-493): the best-span column with no span hit shows the body's first sentence, capped at 120 grapheme clusters, in both ports (Swift `truncateFirstSentence`, Rust `truncate_first_sentence`), pinned by the 18-case `first_sentence_fixtures.json`; ARIA_MCP_INTERFACE §11.1 rule 3 states the rule, with its public twin.

## 14.2.0 -- 2026-11-12

- 2026-11-12 — agent-a6f5ef4f705113d61 (no K or R id cited): moot_vault_job reports each vault job's elapsed time from the job's start to the poll, on an injectable monotonic clock, in the Rust port (the V2 wire field elapsed_ms and the V1 text elapsed_s); four dispatch tests pin it. The Swift port already measured from start at each poll. The AriaMcpKit guide's clock list now anchors the new read at vault_tools.rs:298; the bench-clock comment and the first-party auth header now say what they do. The INTERFACE needs no change: it already says the structured result carries elapsed time.

## 14.3.0 -- 2026-11-12

- 2026-11-12 — agent-ac7cb585c84b4687b (no K or R id; amk-vault-clock-surface): the aria-mcp INTERFACE documents the Rust vault job ledger (VaultJobLedger, VaultJobClock, VaultJobSnapshot) as public surface, and states how the Swift registry measures the same elapsed time; additive, minor.

## 14.4.0 -- 2026-11-12

- 2026-11-12 — agent-a692330df1704ebd4 (no K or R id): the AriaMcpKit HTTP accept loop runs on its own thread with a stop path (spawn_http_server, HttpServerHandle::stop, a poll(2) wake pair), and connections are served by serve_connection and serve_sse_connection; the composer, first-sentence, HTTP fixture and handshake body-cap tests move between the unit and integration groups in both ports; the comments and AGENTS.md on the accept loop, the first-party lane and the Rust wall reads are corrected; test bodies unchanged.

## 14.5.0 -- 2026-11-13

- 2026-11-12 — agent-adcbe76f3a3c7694a (S-509, S-473): AriaMcpKit's Rust accept-loop test entries (serve_http, spawn_http_server, HttpServerHandle, HttpGates, http_gates_from_env) become crate-internal, reached by rust/tests only through http_server::test_seams under the dev-only test-seams feature; run_http_loop stays the product entry; the redaction vectors move to a unit file with bodies unchanged; the Swift saturation test waits on gate depth instead of fixed sleeps.

## 14.6.0 -- 2026-11-13

- 2026-11-13 — agent-aad017808803eb9b3 (S-515 item 4, S-517, S-519): provider 1.3.0 adds moot_review_fact and moot_connection_proposals, its moot_fact_search takes the review-state filter, and 1.2.0 is admitted beside 1.1.0 and 1.0.0; the v2 catalog gains moot_connection_proposals in both ports, and edge rows carry lifecycle in both.

## 15.0.0 -- 2026-11-13

- 2026-11-12 — agent-a9326328acaa14572 (S-195, S-499, S-501, R-1, K-742): AriaMcpKit's estate registry mints GeniusLocusKit's new-database token before each store opens and spends it at creation; a bare-name refusal now applies to a new database only, a major change to the SPEC and INTERFACE.

## 16.0.0 -- 2026-11-14

- 2026-11-13 — agent-a6e4ae56e88a3025e (no K or R id named; settled S-493, S-495): a span row's bestSpan carries the content's own text over the top span hit's word range, capped at 60 words through GeniusLocusKit's span-text accessor, in both ports; withheld bodies carry none, rows with no span keep the first sentence, and selected source evidence and composed rows keep the whole admitted body; INTERFACE 11.1 rule 3 states this, and the published twin is identical to its source.
- 2026-11-13 — amk-bestspan-spec (no K or R id named; settled S-493, S-512): ARIA_MCP_SPEC section 8.3 item 3 describes the best-span column as the span row's own text over the top span hit, capped at 60 words, withheld for a row whose body the privacy projection withholds, with the first body sentence on a row with no span hit; SPEC text only, and the published twin is identical to its source.

## 16.1.0 -- 2026-11-14

- 2026-11-13 — agent-adc23f95918019d15 (no K or R id named): AriaMcpKit refuses JSON nested deeper than 127 containers in both ports, the serde_json limit, with the shared parse-error shape; the Swift parser refuses at the same level in from and parse, and the stdio framing and parse tests run in both ports; the INTERFACE states the bound and names the repeated-key edge; code, tests and interface text only.

## 16.2.0 -- 2026-11-14

- 2026-11-14 — agent-aafd6eab29a595228 (no K or R id named; no settled item): AriaMcpKit's two read snapshots (the lattice body and the admin estates body) encode through one sorted-key helper, SortedJSON, and the snapshot-bytes test now proves the sort on the admin body; served bytes are unchanged and no SPEC or INTERFACE section changes.
- 2026-11-14 — mgr-lane-set-docs (no K or R id named; settled S-527 item 4): MOOT_MGR_SPEC's two Rust port-gap notes (the lane client, and the Rust client following the Rust daemon lane) cite the settled item that names that follow-up; wording only, and no behaviour or INTERFACE section changes.

## 17.0.0 -- 2026-11-14

- 2026-11-14 — agent-a9358774e0b3904d9 (S-537, S-551): the manager-lane types and the recall-policy narrowing move to their own files, the narrowing has a sibling test file, and the snapshot tests that build the HTTP snapshot over a real in-memory estate move to the integration group; the two data and protocol files carry the S-537 exemption from a sibling test file; no SPEC or INTERFACE section changes.

## 17.0.1 -- 2026-11-14

- 2026-11-14 — agent-a4470364bfe6d67ee (no K or R id named; the nesting-depth tests): the two Swift 500k-bracket nesting tests assert the exact nesting refusal at the accepted depth of 127, not any refusal; no SPEC or INTERFACE section changes.

## 18.0.0 -- 2026-11-15

- agent-a5c3d5a23a7e25659: AriaMCPWire: JSONValue.parse refuses a request body that is not UTF-8 (S-561)

## 18.1.0 -- 2026-11-15

- 2026-11-15 — agent-acee2644279cbe7ac (no K or R id named): AriaMcpKit's Swift vault tools read and merge the export manifest through VaultKit's codec; a newer-version manifest, a symlinked manifest path or a symlinked .moot refuses before any estate or vault write, and the INTERFACE says so; tool stamps carry no drawerID and the INTERFACE states the restart consequence; the disk-touching vault tool tests move to the integration group (rule 11); the Rust tools keep their own codec and the INTERFACE names the divergence; no SPEC section changes.

## 18.1.1 -- 2026-11-15

- 2026-11-15 — agent-a5a3ee7b6317ffe88 (S-537 item 3): AriaMcpKit's manifest version gate and export stamp refusal get their own source-named unit tests, the stamp hashing and receipt rules get integration tests on real files, and the ARIA interface names the no-manifest refusal of moot_vault_reconcile (vault_manifest_missing) and marks its manifest path lines external; tests and wording only, no behaviour change.

## 18.2.0 -- 2026-11-15

- 2026-11-15 — agent-a580bfb0472a7b1db (S-584): moot_estate_map counts a room's untombstoned, bulk-exportable drawers in Cluster A only, in both ports, so the map's counts sum to moot_estate_status's memory_count; the Swift port now filters as the Rust port does, with a twin test per port over a real estate holding a superseded and a rejected drawer.

## 18.2.1 -- 2026-11-16

- 2026-11-15 — agent-af835f3a232618e8a (S-154): moot_propose_contradictions files the selected candidates all or nothing in both ports; a storage fault or a poisoned coordinator lock returns operation_failed, not proposal_stale; the contradiction tests of each port read one shared fixture definition per helper.

## 18.3.0 -- 2026-11-16

- 2026-11-16 — agent-af7fd7b9203504f86 (no K or R id): AriaMcpKit's node-name read failures refuse with fixed codes and messages (estate_unavailable for memory get, file and estate map; recall_unavailable for the precise and temporal recalls; orchestration_unavailable for synthesize; lane_unavailable and rerank_unavailable for similar and transcript recall) instead of returning an empty wing and room; the Swift ports emit the same refusals, and ARIA_MCP_INTERFACE documents them.

## 19.0.0 -- 2026-11-17

- 2026-11-16 — agent-a060a411ab3b8a20d (no K or R id; settled S-595): AriaMcpKit answers an id-less `mootx01/host/hosted-estates` notification with a sealed, empty HTTP 204 for a restricted session as well as an unrestricted one; INTERFACE §13.3 says which listing cases are for an unrestricted session.
- 2026-11-16 — agent-ac64ec0eed84df97f (no K or R id; settled S-599): AriaMcpKit's `moot_lens_divergence` answers a lower read failure as `lens_unavailable` with the fixed message in both ports (Swift do/catch, Rust try-form), not `operation_failed`; INTERFACE §13 states the `moot_lens_overlap` refusal per port until amk-overlap-lens-refusal lands.

## 20.0.0 -- 2026-11-17

- 2026-11-17 — agent-ad819fe768f689db9 (S-563, S-595): the signed first-party request builder is one public helper, firstPartySignedRequest, in the AriaMCPTestSupport target, shared by the unit and integration suites; both earlier copies are removed. Restricted-session notifications with params are pinned: a restrict-recall or open-setup-window call with no id and with params gets the sealed empty 204 and does not open the setup window or restrict the session, and the restrict-recall case then shows the session still refusing the manager call. Test-only change; no product behaviour change.

## 20.1.0 -- 2026-11-17

- 2026-11-17 — community-contract-1.2-spec (R-363): ARIA_MCP_SPEC states that the review session read reports skippedCount beside the session (the number of active records the caller's unlock hides, counted and never named; 0 when none), and MOOTX01_CLI_SPEC §10.1 records D-23: the Swift resident alone serves community contract 1.2.0, and the Rust daemon owes it whole, the owed list being apps/mootx01/AGENTS.md §7. Documentation only; Doc-Level minor.

## 20.2.0 -- 2026-11-18

- 2026-11-17 — agent-ae8024867aa4eb653 (no K or R id): AriaMcpKit contradiction analysis references are held per ToolDispatcher, not process-wide. ARIA_MCP_INTERFACE § 14.1 names the public contradictionReferences property; the copies that registering(_:) and withMonitoringControl(_:) return share it; the shared default is removed and AriaV2ContradictionsService takes its references as a required argument.

## 21.0.0 -- 2026-11-18

- 2026-11-18 — agent-a082cc7bc6fc487ae (S-617 item 2, S-628): AriaMcpKit reports a request gate that stays full with no completion past its 900 s bound, as one typed GateLivenessFailure to the host's reporter, in Swift and Rust; the kit never exits.
- 2026-11-18 — amk-gate-liveness-spec (S-617 item 2, S-628): ARIA_MCP_SPEC 6.2 states the gate-liveness rule, the 900 s bound and the typed report, and says the host, not the kit, exits.
- 2026-11-18 — agent-a3683f07ca8ac402b (no K or R id): the owner, manager and unrestricted first-party app sessions review tunnels as the trusted user; a restricted LAN session cannot review, and plain-lane and stdio callers keep agent identity, with their accept refused as user-only.
- 2026-11-18 — amk-s619-spec (S-619, R-369): ARIA MCP SPEC 12.5 and 6.8 say who reviews tunnels as the trusted user and that trust follows how a session was minted; public twin regenerated.

## 22.0.0 -- 2026-11-18

- agent-ad388d1eb54f2ee32: AriaMcpKit Swift: serve a restricted or secret drawer under a grant only after its read-under-grant audit row is written (R-182) (Changed: fn ceiling_sensitivity (packages/kits/AriaMcpKit/rust/src/sensitivity_grant_ledger.rs); Added: fn live_grant (packages/kits/AriaMcpKit/rust/src/sensitivity_grant_ledger.rs), mod read_under_grant_audit (packages/kits/AriaMcpKit/rust/src/v2/mod.rs), const MAXIMUM_RERUNS (packages/kits/AriaMcpKit/rust/src/v2/read_under_grant_audit/admit_with_rerun.rs), fn admit_with_rerun (packages/kits/AriaMcpKit/rust/src/v2/read_under_grant_audit/admit_with_rerun.rs), fn diagnostic_line (packages/kits/AriaMcpKit/rust/src/v2/read_under_grant_audit/diagnostic_line.rs), struct ReadUnderGrantAdmission (packages/kits/AriaMcpKit/rust/src/v2/read_under_grant_audit/read_under_grant_admission.rs), struct ReadUnderGrantCandidate (packages/kits/AriaMcpKit/rust/src/v2/read_under_grant_audit/read_under_grant_candidate.rs))
- 2026-11-18 — amk-r182-spec (R-182): ARIA_MCP SPEC §12.4 and ADR-025 §4 each gain the sentence that a restricted or secret drawer whose read-under-grant row cannot be written is not served, with the stderr line and no marker in the reply.

## 23.0.0 -- 2026-11-21

- 2026-11-20 — agent-ac51bbbb7afd64746 (no K or R id): the AriaMcpKit user-only memory tests pin the refusals in both ports: a refused accept or a refused confirm of a proposal leaves the row unchanged (state, trust, confirmation and bitmaps); a refused accept records no dereference and a refused confirm of a proposal records one; the above-ceiling case is a pending proposal that stays memory_not_found; the trusted user's accept of an active trust-proposed row succeeds, moves the row to accepted and records the dereference; the Rust confirm route is driven for the same refusal; the unit suite names the integration test that proves the trusted accept's pass-through.
- amk-accept-user-only-spec: docs(orc): ARIA_MCP_SPEC §12.5 — accept and confirm of a proposal are user-only (S-642, S-643)
- 2026-11-20 — amk-user-only-refusal-spec (no K or R id): the ARIA MCP spec names the scope of the user-only refusal: a non-user accept of any memory on moot_update_memory, a non-user confirm of a proposal on moot_update_memory and moot_confirm_memory, and a non-user accept of a tunnel on moot_review_tunnel; both ports carry the reference refusal's message and data.path on every lane that serves the operation; only the tunnel accept refusal sets allowed (endorse, reject); the reward trace follows where each check runs. The public twin is regenerated by make public-docs at promotion.
- 2026-11-20 — amk-s125-who-decides: the ARIA MCP spec's user-only section (§12.5) states which callers the exportable-recall session cannot serve (accept a memory, confirm a proposal, accept a tunnel), and that over the LAN lane it cannot review, since the lane's read-only allowlist omits the review tool. Documents only, with its public twin; the wording matches the code.
- 2026-11-20 — agent-a1524f53e8fb6c028 (AriaMcpKit): a launch-order test checks that a host records the ONNX Runtime library once, before any worker starts. A test-only launch probe reports those steps, and the workers added to a running host. The probe is a dev-only seam (feature test-seams) documented in INTERFACE; the recording step moved to its own file. No product behaviour changes.

## 24.0.0 -- 2026-11-22

- 2026-11-21 — agent-aac1538dd75e8495d (AriaMcpKit, the Rust provider on the manager lane, Rust-half set R-364; S-697, ARIA_MCP_SPEC § 12.5; INTERFACE level major): the Rust stable provider's manager session acts as the trusted user on tunnel reviews, memory accept and confirm through update, and confirm, and keeps the first-party provider identity on every other mutation, as the Swift provider does. The user-only refusals reach every other session. The memory-read confirmation field is spelled in camel case in both ports (`userConfirmed`, `automatedConfirmed`, and so on), as the INTERFACE now states. The stop-signal tests no longer start threads; the twin tests take their Swift names.
- 2026-11-21 — agent-aea07b680dacc7645 (AriaMcpKit, Rust half of the vault tools, in the Rust-half set R-364; no K id in the request): the Rust vault tools read, merge and re-stamp `.moot/export-manifest.json` through VaultKit's manifest codec, as the Swift tools do. Export stamps only the paths it wrote and refuses a manifest newer than version 2, an undecodable one or a symbolic link before it writes any note, recording no job. Reconcile's dry run reads a newer manifest; its apply refuses it before the import. Both ports answer `vault_manifest_missing` when there is no manifest. The INTERFACE records the Rust codec, and the §17 divergence row names the export's failure form. The Swift and Rust note-hash and symlink tests move to the integration group, and the symlink tests target a legal manifest and assert the refusal and the target's bytes.
- 2026-11-18 — rust-half-docs (S-529, S-533, S-538, S-547, S-549, R-364): the Rust half of moot-mgr closes its daemon gap lines in the design documents.
- 2026-11-20 — rust-half-docs (R-364, R-369 item 3, S-529, S-533, S-538, S-539, S-563; Kong rust-half-docs#1): the spec set states the Rust half as built: the Rust community half and manager lane (MOOTX01_CLI_SPEC §5.18 and §5.23, D-23), the Rust resident vault sync (VAULTKIT_SPEC), the stable first-party provider and community hook on the manager lane (ARIA_MCP_SPEC §12.5, §13), the Rust manager-lane client (MOOT_MGR_SPEC §14, §17) and the Rust default host (§5.23: the dispatcher always holds its default estate). Open: the LAN paragraph's ledger-count sentence is a comment finding for orc (rust-half-docs#1).

## 24.1.0 -- 2026-11-22

- 2026-11-20 — amk-rerun-diagnostic-spec (S-675): The ARIA specification says that when the sensitivity rerun that refills a read fails, the reply is the last audited result with the failed drawers removed, and the server writes one diagnostic line with the estate and grant but no error text. The rerun change the line describes is not yet in the tree; its lane lands it.

## 25.0.0 -- 2026-11-28

- 2026-11-22 — yvotuzpnrxwtomkrmowplztmmsnptkpq (AriaMcpKit objective 2 carry): the AriaMcpKit test groups move in both ports (socket, re-exec, worker-poll and child-launch tests to integration; EstateHost T2 to validation); shared test helpers split one per file; INTERFACE 15.2 names the test-seams modules as test-only support.
- ztqxvozmxkpppvsxzoyrvnvwvwmlrsyk: AriaMcpKit: R-378 withdraws the grant floor (a live grant lifts reads and never raises a filing's tier; omitted tier files normal, an explicit lower tier is filed as given, both ports, legacy and v2 moot_file_memory and the memory adapter), and Rust SQLite opens admit an existing file and refuse a no-ledger file as not-an-estate, bytes unchanged (S-234 R-1, K-746)
- rmpqvpovknxkzvnvmzmykkxrryymprov: orc: R-378 in ARIA_MCP_SPEC § 12.4 and MOOT_MEMORY_ADAPTER_SPEC I-8 and B-4 (a live grant lifts reads and never sets a filing's tier); the rulings document removed from the working tree (Bob, ceremony cuts step 3; git keeps every line); GENIUSLOCUSKIT_INTERFACE public twin for GeniusLocusKit szvlpvpr
- wzypyqomotmuruummvmssrwnqzornkyx: AriaMcpKit: public-lane head grammar matches LoopbackHTTP (S-688, S-689, token names); typed storage-unavailable text; pre-ledger refusal; deterministic dream associates test
- pxlxruyqqkwpkyxskqlzkuqtpzosrxuv: AriaMcpKit: weights_id rename, private mount-skip and vault-export log lines, first-party root entries, dream duty refusal text
- kxmxpowqwvqyostwsuzouxsmsvptqoux: AriaMcpKit: governor-mountskip (typed Rust mount-skip report, NK two-arg policy store, one HTTP head parse, memory-tool log privacy, argv-zero child ZIT)
- wrsqmykzlvkzkppzkqsulputtvvtrzzm: AriaMcpKit: reindex drain wait retries on DrainTimeout with a budget (queue_unqueued_encode_owed takes a drain wait budget); first-party root providers internal behind keychainRoot: and testRoot: (steps A and B narrow a3683f07#2 and leave it open); tool lists cached per vault flag; header values trimmed of SP/HTAB only; selector refuses over-512-token sources before register; read-under-grant audit seam; vault OKF navigation stems strip every trailing .md; runtime test tidy; HTTP counter test comments made true; admit stamp comment.
- wwpxkoululmvwkympulpokyqlmqopnox: AriaMcpKit: combined-amk-1126 (R-370 write confirmations, governor store parameter callers, admit migration-required text, overlap lens carry, guard-bar docs, Keychain lookup internal, dream runner typed parity, manager-session guard step B, selector window check, interface tools cache comment)
- rpmnktwrnlpxxyztlkvquopoutsnnsky: orc: R-370 in ARIA_MCP_SPEC (a v2 write reply carries only what the server minted, chose or changed; moot_file_memory answers one line; the scored reclassify apply refuses a duplicate source id); the manager lane takes a capability only the first-party authenticator issues (ARIA_MCP_SPEC, FIRST_PARTY_PROVIDER_INTERFACE, MOOTX01_CLI_SPEC); MOOTX01_CLI_SPEC: interrupted transfer jobs, dream refusals exit 1 in both ports while any other Rust fact-extraction error is logged and the run goes on, the Swift no-stamp serve text and re-anchored ServeCommand cites; MOOT_MGR_SPEC daemon gaps; the embedded installer bundle regenerated for the AriaMcpKit selected release; every public twin regenerated on the set's merge
- xumwskrqnqlksqtlxtzlrpnvnuxmwvzp: AriaMcpKit: Rust manager-session capability, recall-policy user binding in both ports, dream String wrapper retired
- qysunsypnzlrnpklmvqqlslrpqsmnnov: docs(orc): land the lanes' SPEC drafts, cite AriaMcpKit by symbol in the server SPEC
- pmxokrowwnzxtyvkzorwrmslxwpmyxqy: AriaMcpKit: first-party adder parity and a true recall_policy_restricted message
- qslkwqllzsuzxzvnzlvnsqzuustmownr: docs(orc): land AriaMcpKit, GeniusLocusKit and CorpusKit SPEC drafts, regenerate six twins
- yprzqvlzkspmpxvryrxynqsxmqvksrpn: AriaMcpKit: a typed trusted-user identity for the user-only checks
- zpxlmxypzlsvqvpsqxxpyskmvuuouttz: docs(orc): land the trusted-user and committed-mutation SPEC drafts, regenerate three twins
- tznkpqnotvlpukulknzqsvpsrsnmmkyx: AriaMcpKit: trusted-user ties, first-party reward marks and the first-party frozen gate
- vtukzulpxukrlszxnmtrozvluuxlswom: SPEC lines for the CloudKit delete parity, the first-party frozen gate and reward marks, and a failed duty done reply; public twins regenerated
- xtsvwwyvlsltllztooozztsvonypyoqt: SPEC lines for the resident daemon's frozen refusal and the install reuse open, the VaultKit C-10 parity sentence, and re-pointed daemon cites; public twins regenerated
- vxomyopryntsqpxqluukuvwwntsrwpok: AriaMcpKit: every AriaResident duty line prints paid, refused, skipped and remaining through one formatter per port; EstatePosture builds the frozen-with-HTTP refusal line for a named host in both ports
- nnrwxstknwwwskwsntyutswkvxvsxpns: AriaMcpKit docs: the frozen-with-HTTP refusal line is printed by whichever host calls it, passed its own name, in both ports and the interface; no caller list

## 25.1.0 -- 2026-11-29

- krlklnrwsrqsztsxqzlvtpwwmutmqqom: AriaMcpKit: runtime starts and dreams with no fact-extraction package; one notice per extractor build that finds none, in SPEC 8.5.3 words, both ports; Swift resident no longer re-resolves every tick; Rust mootai notice per build and silent while off; tests in both ports

## 25.2.0 -- 2026-11-30

- zmuqtywszzvsnsrxqswuxyzszktquzyp: AriaMcpKit: fact extraction off, resident side (ARIA_MCP_SPEC 8.5.3). Rust resident rebuilds the fact extractor when fact extraction is turned on and when signal 14 is registered again; a rebuild that finds no extractor detaches the earlier one in both ports. Each build that finds no extractor prints the 8.5.3 notice while the switch is on, including the Rust poisoned-lock, unreadable-preference and rejected-worker paths; silent while off. SPEC 8.5.3 notice and rebuild-stops sentences. Tests open the GeniusLocusKit test-only permit where they expect extraction; child-process tests moved to integration; three fact-extraction tests tightened and a Rust drain-lane twin added. ToolMutationInventory comments corrected.

## 26.0.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- yutwquzxozuwnklmlyvmtnolsnokvyut: land yutwquzxozuwnklmlyvmtnolsnokvyut (zone/orc)
- woqooumwrntmzzrvoxsvzkunrmkmzzyq: land woqooumwrntmzzrvoxsvzkunrmkmzzyq (zone/AriaMcpKit)
- ztltnypxuynzknnqzqwwmlvonrxymywz: land ztltnypxuynzknnqzqwwmlvonrxymywz (zone/AriaMcpKit)
- nyrstlqwtounwzmvnzsyvzotlmozzrnp: land nyrstlqwtounwzmvnzsyvzotlmozzrnp (zone/AriaMcpKit)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- murlqwtxwtmntnlurturzrnxzzspktqm: land murlqwtxwtmntnlurturzrnxzzspktqm (zone/AriaMcpKit)
- tynyynswslyzllwpsqokuxmzulkktowk: land tynyynswslyzllwpsqokuxmzulkktowk (zone/orc)
- xrpqrtqoukprqxoxvlyoqypukvtqtrps: land xrpqrtqoukprqxoxvlyoqypukvtqtrps (zone/AriaMcpKit)
- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- rnzprpxotkmokopznurylrvxqytnxwmp: land rnzprpxotkmokopznurylrvxqytnxwmp (zone/AriaMcpKit)
- sxozlvvmoutmsmtqxuywurttqrtloxmo: refactor(AriaMcpKit): M3's last test slice, unused and duplicate code removed, comments and docs re-cited

## 26.0.1 -- 2026-12-09

- oxxqtzvpxswzkkrtqvvsklpomqsoxqwy: AriaMcpKit: provenance-sensitivity gates use LocusKit's fail-closed decode

## 26.0.2 -- 2026-12-09

- mxylllzlxwqsvnytzzxrrnouyqknsoym: orc: spec text for published code. MODELRUNTIMEKIT_SPEC says MootAIChild refuses a mootai path that is not a regular file with an exec bit, symlinks followed, in both ports, and that no check ties the child to the running image. ARIA_MCP_SPEC 8.3 says a candidate row withholds sscFacts for a drawer whose undeclared provenance sensitivity LocusKit's fail-closed decode reads as secret. MOOTX01_CLI_SPEC cites follow the code on develop. ENGRAMLIB_SPEC states the wire surface EngramLib exposes through the Engram alias, the WireError name in both ports and a new conformance item C-5 for the wire form. jin.toml adds the zone-level idle-watch startup-boundary check. Public copies regenerated.

## 27.0.0 -- 2026-12-10

- kluvqtrlowmmzuwosllpumqvwkzlzxon: AriaMcpKit: a closed estate ends workers quietly; EstateNotOpen stays typed

## 27.1.0 -- 2026-12-10

- tqnnnrzxrsxsslrwuwpplptknxxuymmy: feat(AriaMcpKit): Rust dream runs REM first and names the step a closed estate stops it at; shared Rust helpers; tests pass now explicitly

## 27.1.1 -- 2026-12-10

- zkqoupvlmxrqxqlxvszxqwtrsnvumrny: docs(AriaMcpKit): ARIA_MCP_INTERFACE separates the fact cycle's step label from the dream's preference read

## 27.2.0 -- 2026-12-10

- olsntrwzpmvxqnmvkttzoulvuuronptq: feat(AriaMcpKit): the Rust dream takes an after-open hook that runs before the first REM cycle

## 27.2.1 -- 2026-12-10

- lzvvvszopzlqxwmwqtszynzkwszxwrqx: orc: MOOTX01_CLI_SPEC 5.5 states the drain instants; SYNAPSEKIT_SPEC B-13b names CorpusKit's post-publish rebuild and BETA compaction in place of THETA; MOOTX01_CLI_INTERFACE says a fact-extraction preference read storage error exits 1 in both ports; ARIA_MCP_SPEC says the one-shot dream ends on a failed open, a closed estate or a failed preference read, and a resident worker ends silently on a closed estate; SIGNAL_SCHEDULE_SPEC states one dream order for both ports and drops the order gap; jin.toml lists scripts/build_target_scheme.py wherever narrow_scheme.py is listed. Public twins regenerated.

## 28.0.0 -- 2026-12-10

- rlqmrupqqrwnqsxqtktoxwntwlympqlm: refactor(AriaMcpKit): drop the HNSW maintenance adapters' float-index rebuild, which the seam no longer declares

## 28.0.1 -- 2026-12-10

- rmtryqyzlklnknyysrrylplsumotpout: docs: dream after-open manifest refresh and its fatal AfterOpen line in MOOTX01_CLI_INTERFACE, MOOTX01_CLI_SPEC and ARIA_MCP_SPEC; CLI_SPEC upgrade cites re-anchored

## 28.0.1 -- 2026-12-10

- trwnoqlmkpxsxwvnmptlkonyxrsmyyvv: docs: GENIUSLOCUSKIT_SPEC I-8 and K-284 for GLK now stage 4 (propose, addDiaryEntry, vagueRecall and associate take a staged now); NEURONKIT_INTERFACE/SPEC try_load_policy; ARIA_MCP_INTERFACE: both ports run the four REM cycles

## 28.0.2 -- 2026-12-10

- nxvqlvvxtmkmunyrqwmwyqzyszmpxtmz: AriaMcpKit: settle-loop retry wait after the batch; one dream runner entry; dream policy read gates REM-BETA as in Swift; callers pass their instant to GLK and LocusKit

## 29.0.0 -- 2026-12-14

- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- ntoonqyzluznknmqqnsppnqunqlxpnwp: land ntoonqyzluznknmqqnsppnqunqlxpnwp (AriaMcpKit)
- ostvqqzxrntnkptvwvlykvnmuxuxrouu: land ostvqqzxrntnkptvwvlykvnmuxuxrouu (orc)
- pmsymsrmtmuvyuqmuxypwptwpoxmxrnl: AriaMcpKit: ntoonqyz fix-forwards: Host 421 counted in transport telemetry on every non-SSE serve path (both ports), the Candle lattice refusal pinned, first-party refusal versions from named constants, debt_enumeration in the integration group, docs after the one catalog source
- spuqupxtllylwpwooozmvlmprkrmxxsq: land spuqupxtllylwpwooozmvlmprkrmxxsq (AriaMcpKit)
- zkqnwqzpknquynxmkwswnxnqyrzusoqz: land zkqnwqzpknquynxmkwswnxnqyrzusoqz (AriaMcpKit)
- yrypwvurrzpvrvmqqxttxtlxlqosvrlq: AriaMcpKit serves through ServingLib in Swift and Rust (set serve-through, M5): its own JSON-RPC frames, MCP framing, Host/Origin guards, shedding gate and liveness monitor, and first-party lane protocol copies are deleted, and both ports use ServingLib's
- xvnwlqqowummktyqpsvrspmluouvmusz: orc: specs after serve-through. ADR 0048: no package re-exports ServingLib's types; ARIA_MCP_INTERFACE 2.2, 2.3, 13.4, 14.1, 14.2.1, 14.5, 15.1, 15.2 and MOOTINTENTKIT_SPEC 3 name ServingLib as the home of the moved types. ADR 0049: ServingLib keeps the ProviderVersionVector type and the host owns its values (SERVINGLIB_SPEC 4 item 6, 5). ADR 0050: ServingLib's loopback_host_vectors.json is the source of the Host table (7). FACTEXTRACTIONKIT_SPEC: the finder package span_budget range is 1...2046, and the Rust v2 judge runs J-v24 fp16 on onnx with its export receipt.
- kmulpqrmtvmlmyttpmxkpurxwzwlkwrs: AriaMcpKit docs pass for serve-through and serve-guards (docs only): ARIA_MCP_INTERFACE, ARIA_MCP_SPEC and AGENTS.md describe serving through ServingLib as the code does (envelope API and key order, parse gates, Rust result conversion, Host/Origin guards with 421 before the body, the 503 writers, the schema_version gate, SystemServingClock, StderrLogger and JSONRPCHandler, dependencies). Public twins regenerated.
- mwlrkxsuunnktptyrnrzmlpqummwnwtx: squash zone/orc
- yspmktlsmuvsvtonvovkuptrszlqpoms: land yspmktlsmuvsvtonvovkuptrszlqpoms (orc)
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- nqrmxosmnrutnnkxtlpryqwrmoqsqkzu: orc: spec and ADRs for the ONNX provider lists and the Windows installers. ADR 0074: each list of a rung starts a fresh session with the caller's settings, and a build or configure failure is that list's error (ONNXRUNTIMELIB_SPEC 8). ADR 0075: a placement record names the unit and carries no provider list name. FACTEXTRACTIONKIT: J-v23's ONNX form needs no vitisai block. MODELRUNTIMEKIT_SPEC: mootai compile usage as mx-install-compile built it, and the mootai status line (ADR 0056 built: a load ends only on its answer or the child's exit). ARIA_MCP_SPEC 6.4: a synthesized reply carries the request's id and a relayed body is written as sent (ADR 0068); ADR 0076. INSTALLER_INTERFACE: both PowerShell installers stop running services before they place binaries.

## 29.1.0 -- 2026-12-14

- rywylypwmyzqrnwzuxuyvmyxwzqsyksk: AriaMcpKit: member_descriptors and judge_descriptor public for mootx01's mootai compile; Rust calls ServingLib 2.0.0 for the serde-to-JsonValue conversion and the pre-routing refusal; INTERFACE and AGENTS.md follow.

## 30.0.0 -- 2026-12-15

- lskpnnwzrqsspvswrwmtrlnyzyrtsymp: AriaMcpKit fix-forward of rywylypw: Rust route() calls ServingLib route_serving_request through AriaHostRoutes and a DispatcherJSONRPCHandler (wire bytes unchanged); judge_descriptor and the Arctic judge_package share one judge loader; the descriptor tests use the shared judge fixture and assert what their names say.

## 30.0.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 31.0.0 -- 2026-12-15

- zlolqtvkqnwqqutouknwqwopwmtqnrny: land zlolqtvkqnwqqutouknwqwopwmtqnrny (AriaMcpKit)

## 31.0.1 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 31.0.2 -- 2026-12-16

- uszmymrykmnytzxsznlnslouotkmyszp: orc: ADR 0113 uninstall picker pre-check, ADR 0114 Rust ONNX finder/judge with no runtime reads unavailableBackend (MRK SPEC), ADR 0115 upgrade PATH kind warning (INSTALLER_INTERFACE), FEK SPEC Tiny extractor compile status, ARIA_MCP_INTERFACE result keys in UTF-8 byte order both ports

## 31.0.3 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 31.1.0 -- 2026-12-16

- zwxxqruuqlwytlzosvvqrkvzllotkkxt: land zwxxqruuqlwytlzosvvqrkvzllotkkxt (AriaMcpKit)

## 31.1.1 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 31.1.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 31.1.3 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 32.0.0 -- 2026-12-24

- vpxsxulkovxyowkmypuvzxsnwzttttzm: land vpxsxulkovxyowkmypuvzxsnwzttttzm (AriaMcpKit)

## 32.0.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 32.0.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 32.0.3 -- 2026-12-24

- rplkqmlszppxtwvxmqlluoywttxlzstw: land rplkqmlszppxtwvxmqlluoywttxlzstw (AriaMcpKit)

## 34.0.0 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
- ztplsutynntnnvrzupkolqmyzzolotqw: land ztplsutynntnnvrzupkolqmyzzolotqw (AriaMcpKit)

## 34.1.0 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
- ssrztomknksxuryukryqpxvxmkrxponq: land ssrztomknksxuryukryqpxvxmkrxponq (AriaMcpKit)
