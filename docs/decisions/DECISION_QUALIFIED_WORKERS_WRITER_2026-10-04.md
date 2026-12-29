---
status: proposed
question: What writes qualified-workers.json, and how does the CHOSEN install come to rank above the stand-in?
authors: MOOTx01 maintainers
date: 2026-10-26
version: 0.1.2
description: Open question from the equal-rank tie-break work; no product step writes the receiver and worker trust catalog.
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (§ Common identities and local acceptance, § Transferred derivations and local acceptance, § Qualified worker selection and truthful debt)
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (4.51.0, the active-recipe tie-break)
supersedes: none
context:
  - the ruling says the CHOSEN install must rank its workers above the stand-in in qualified-workers.json
  - the file is only read (PreferredWorkerConfiguration.load, DerivationReceiverConfiguration.load, both ports); nothing writes it, including `mootx01 models install`
  - with no file the drain ranks its own results 1 and the active-recipe tier (GLK SPEC 4.51.0) selects the CHOSEN result on that device; the receiver accepts no transferred result
  - rank is the only acceptance tier that converges devices on different recipes
---

# Who writes qualified-workers.json

## Context

`qualified-workers.json` carries two things: the profiles a device trusts when it receives a peer's derivation
result (`DerivationReceiverConfiguration`), and the ranked catalog the preferred-worker duty and the provider
upgrade read (`PreferredWorkerConfiguration`). Both ports read it from the estate settings directory. No product
step writes it.

The active recipe breaks equal-rank acceptance ties (GENIUSLOCUSKIT_SPEC 4.51.0). That is enough on one device. Across
devices on different recipes only rank converges, so the brief asked that installing the CHOSEN models rank them
above the stand-in in this file.

## Candidates

- **A. `models install` writes or merges a catalog entry per installed extractor, with a manifest-declared rank.**
  Needs a manifest field and merge rules against operator edits, both ports. The file is also the receiver's trust
  list, so a package manifest would set which peer results this device accepts. That is a security decision
  (a security review), not an install step.
- **B. The file stays operator-provided; the spec states that a new recipe's profile must carry a higher rank than
  the one it replaces.** No product writer; a single device is unaffected (the active-recipe tier selects); a mixed
  fleet does not converge on CHOSEN until someone ranks it.
- **C. A qualification step that measures a package's quality writes its rank.** The rank then means what the
  spec says it means (measured provider quality). A larger piece of work.

## Disposition

Open. The review recommends B now and C as the eventual writer, and rejects A. Awaiting a ruling.

## Changelog

- 0.1.2 (2026-10-26): Team-process words reworded for publication (K-722).
- 0.1.1 (2026-10-13): Changelog wording: process references removed. No contract change.
