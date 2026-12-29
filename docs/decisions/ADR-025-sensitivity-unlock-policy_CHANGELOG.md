# ADR-025-sensitivity-unlock-policy changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ADR-025-sensitivity-unlock-policy.md on 2026-11-13

| Version | Date | Change |
|---|---|---|
| 1.0.0 | 2026-07-04 | Initial decided record. |
| 1.0.1 | 2026-07-05 | §3: added implementation note clarifying that the advisory-stat mechanism uses a limit-1 bitmap probe (not a write-path counter), explaining why the probe is privacy-equivalent to the §3 "cheap estate-level stat" description. |
| 1.1.0 | 2026-10-15 | §2 Rust: the tier passwords are per install, in a sidecar in the configuration directory, verified by the CLI. This is how the code has worked since 2026-07-05; the record said estate meta and daemon-side (ruling R-27). |
| 1.1.1 | 2026-10-26 | §3 note and the 1.1.0 entry: removed work-stage labels. No contract change. |

## 1.1.2 -- 2026-11-13

- 2026-11-13 — ce-prep-rulings-shas (no K or R id named): the public docs carry the rulings note for the community edition, and the EE commit citations in the listed changelog, decision and reference lines are reworded in words or dropped; no version, date or entry is changed.

## 1.2.0 -- 2026-11-18

- 2026-11-18 — amk-r182-spec (R-182): ARIA_MCP SPEC §12.4 and ADR-025 §4 each gain the sentence that a restricted or secret drawer whose read-under-grant row cannot be written is not served, with the stderr line and no marker in the reply.
