# Editions

*One engine. A free Community product, a personal Pro product, and an Enterprise product for organizations.*

---

The engine under MOOTx01 is open source under the Apache License, Version 2.0. Anyone can use it, change it, embed it, or sell something built on it. We make our living on the products built on top of that engine and on standing behind deployments for organizations that need a contract.

Two sets of names come up on this page, and they mean different things:

- **Repositories.** The Community Edition repository (`mootx01-ce`) is public. It holds the open engine and the open **MOOTx01 Community** desktop app. The Enterprise Edition repository is our private workshop. It holds **MOOTx01 Pro** and **MOOTx01 Enterprise**, plus the Community source.
- **Products.** The native app comes in three levels: Community, Pro, and Enterprise.

Both repositories carry the same engine code. Community makes the engine yours to run anywhere. Pro makes it easy across one person's Apple devices. Enterprise makes it deployable in places where unsupported software is not allowed.

## What each product includes

Each level contains everything in the level below it. Pro has every Community feature. Enterprise has every Pro feature. A settings choice can simplify the interface, but it never unlocks a higher level.

| Capability family | Community | Pro | Enterprise |
|---|:---:|:---:|:---:|
| Local encrypted estate; Capture, Recall, Review; Quick Capture | ✓ | ✓ | ✓ |
| ARIA/MCP, Product Dock, portable LAN, import/export | ✓ | ✓ | ✓ |
| Transparent engine, tool, and edge diagnostics | ✓ | ✓ | ✓ |
| macOS desktop application | ✓ | ✓ | ✓ |
| Windows desktop application | Planned | Not included | Depends on deployment |
| iPhone and iPad applications | Not included | ✓ | ✓ |
| On-device Intelligence and Apple system surfaces | Not included | ✓ | ✓ |
| Personal iCloud sync, federation, miners, and work packets | Not included | ✓ | ✓ |
| Organization identity, policy, federation, and remote administration | Not included | Not included | ✓ |
| Managed deployment, audit/compliance assurance, certified integrations | Not included | Not included | ✓ |

Some things always stay in Community: the trust features, importing and exporting your own memory, and the ability to leave. Enterprise adds controls for organizations on top of that. It never takes a person's estate away from that person.

---

## The open engine

Everything in the Community Edition repository is Apache-2.0. That includes the twenty-four foundation libraries and kits; the composition layer, GeniusLocusKit, which handles estates, grants, federation, and combined recall; the Brain layers, NeuronKit and CognitionKit, which also publish together as the `moot-cognition` repository; VaultKit; the ARIA interfaces; the conformance harness; the architecture specification; and the MOOTx01 Community app.

It runs wherever you put it: a laptop, a phone, a home server, a machine in a closet, or a cloud tenant you run yourself. There is no cloud requirement, no vendor account, no license meter, and no restriction on use. Commercial embedding, hosted services, and managed offerings are all allowed.

The four foundation SDK repositories (`moot-core`, `moot-semantics`, `moot-system`, and `moot-memory`) are still published under Apache-2.0. Now that the whole engine is under the same license, they grant the same rights as the main repository. We keep them because they give downstream builders small, stable dependencies.

The open engine comes with no service agreement, no supported builds, no indemnification, and no compliance paperwork. You are responsible for your own deployment. That is the right deal for most people. It is not the right deal for everyone, which is why the commercial products exist.

## The applications

One app family, three products, each containing the one before it:

```text
Community ⊂ Pro ⊂ Enterprise
```

**MOOTx01 Community** is Apache-2.0 and lives in the Community Edition repository. It is the complete desktop loop for one owner: a local encrypted estate, Capture, Recall, Review, Quick Capture, ARIA/MCP, the Product Dock, portable LAN serving, import and export, and diagnostics that show the engine, tools, and connections. It runs on macOS today. A Windows version is planned.

## Commercial products

**MOOTx01 Pro** is the paid personal app for macOS, iPhone, and iPad. It adds the Apple layer: on-device Intelligence, Siri, Shortcuts, App Intents, the Share Sheet, widgets, Spotlight, iCloud sync, personal federation, attended miners, and work packets. Pro is sold through the App Store. Its source is not published.

**MOOTx01 Enterprise** is the paid app for organizations. It adds organizational identity, managed policy and federation, remote administration, managed deployment, audit and compliance assurance, and certified integrations. When we name an Enterprise capability here, we are not claiming it has shipped. A feature counts as shipped only after it passes its own release checks.

Pro does not give anyone else ownership or control of a person's estate. Every Community feature stays in Community. The paid products add layers on top. They never hold the open app hostage.

## Enterprise: standing behind a deployment

Enterprise runs the same engine. What it adds is the organizational layer and the commitments that come with a contract.

Some organizations are not allowed to run unsupported open source software. Regulated industries, large companies, and anyone whose legal or compliance rules require a contract behind their software fall into this group. We do not see that as a problem with open source. It is simply how those environments work.

For them, Enterprise provides:

- **Supported builds.** Hardened, tested, and packaged for production, with response and maintenance commitments.
- **Compliance material.** The evidence packages that FedRAMP-aligned and CMMC-aligned deployments require, spelled out in each agreement rather than implied by the product name.
- **FIPS Sponsorship Program.** The engine is built to be FIPS-ready. Its cryptography is our own conformance-tested code plus modules that are already validated. Full CMVP validation is a lab process that takes months and costs real money. We do it together with a sponsoring organization, which funds the validation and receives a multi-year support and maintenance agreement in return.
- **Certified integrations and indemnification.**
- **Language editions.** The Go implementation, for financial-sector use, and the planned C edition, built to run almost anywhere, ship only in Enterprise. Swift (Apple silicon) and Rust (PC and Linux) are the open reference implementations. The standalone Python build arrives in the open engine at its v1.0 and runs on a single machine by design, for supply-chain reasons we document in the engineering references.

Enterprise clients can also see two things under NDA: the full mathematical treatment of the engine's algorithms, and the knowledge-sharing RFC before its public release. The NDA on the RFC is a review period before we publish it openly. It is not a wall around a private standard.

## Why we chose this structure

In August 2026 we changed the engine's license from FSL-1.1-ALv2 to Apache-2.0, and we made the change apply to past releases too ([`RELICENSE.md`](./RELICENSE.md)). Here is why.

We started with the FSL to stop a competitor from reselling our code. Over time we learned that is not the competition that exists. In this field, a working memory engine can be rebuilt from scratch in a few months. A use restriction taxes every person who adopts the code in good faith and slows down no rival at all.

What cannot be rebuilt in a few months is different: the estate a person builds up over time, the assurance a vendor stands behind, the products on top, and the trademark. So the code is free, and the business is everything a license cannot copy.

The three products support each other. Community adoption brings people and builders in. Pro pays for a polished personal product. Enterprise pays for the operational work organizations need. None of them undercuts the others.

The rule we hold to is short: **the code is free, and assurance is Enterprise.** A MOOT is always free, at home, at work, embedded, hosted, and at any scale. Commercial agreements are for organizations that want commitments: supported builds, compliance evidence, certified integrations, the commercial apps, and sponsored validation.

Red Hat proved this model. RHEL did not win by restricting Linux. It won on being the credible way to run Linux where running it is hardest, plus a trademark a rebuild could not use. Our protection rests in the same place.

One commitment does not change: ARIA stays open. The interface specification, the grammar, and the conformance vectors are free for everyone, so anyone can implement MOOTx01, test against it, and reach their own estate. Your memory belongs to you.

Trademark rights in MOOTx01, MOOT, and ARIA are separate from the source license ([`TRADEMARKS.md`](./TRADEMARKS.md)).

---

*The binding license is the repository [`LICENSE`](./LICENSE). [`LICENSING.md`](./LICENSING.md) explains the model in plain language.*
