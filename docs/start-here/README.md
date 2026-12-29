---
title: "Start Here"
subtitle: "Where to begin, depending on why you came"
author: "MOOTx01 maintainers"
date: "2026-09-24"
---

# Start Here

People arrive at MOOTx01 for different reasons. Some want to know what it is. Some want it running on their computer by tonight. Some want to build it into their own software. We wrote a first page for each of them. Pick the one that sounds like you. Each page stands on its own, so you do not need to read them in order.

## If you want to understand it

**[`END_USER_EXPLAINER.md`](END_USER_EXPLAINER.md)** is the shortest plain-English explanation we have. It covers what MOOTx01 is, what gets installed, what the two local addresses are for, and what to ask your AI once it is running. Start here if you are not technical.

**[`SUBSTRATE_FOR_USERS.md`](SUBSTRATE_FOR_USERS.md)** explains the machinery under the floor for someone who wants to know what they are trusting. It names a couple of the techniques, such as locality-sensitive hashing and CRDTs, so you can see they are real, and leaves the math to the technical guides.

## If you want it running

**[`INSTALLING_MOOTX01.md`](INSTALLING_MOOTX01.md)** walks through what `mootx01 install` sets up, how the background service works, how your AI tools connect to it, the install options, how to turn monitoring on, and the problems people run into most. Start here for a first install or when an AI tool will not connect.

**[`INSTALL_SURFACE.md`](INSTALL_SURFACE.md)** is the install fact sheet: default addresses, the install steps, which platforms are supported, the commands you should expect to see, environment variables, how to check the install, and how to remove it. When another page and this one disagree about what an install does, this one is right.

**[`OBSIDIAN_VAULT.md`](OBSIDIAN_VAULT.md)** covers using MOOTx01 with a folder of Markdown notes or an Obsidian vault: exporting, importing, checking what has changed, and what is planned next.

## If you want an AI to install it for you

**[`AI_START_HERE.md`](../../AI_START_HERE.md)**, at the top of the repository, is written for the AI assistant. Point your assistant at it and ask it to explain and install MOOTx01. It gives the assistant safety rules, a step-by-step install for your platform, and the checks to run afterward, so it does not have to improvise.

**[`AI_INSTALL_MANIFEST.json`](AI_INSTALL_MANIFEST.json)** holds the same install facts as structured data for an AI agent to read before it acts: commands, ports, checks, adapter locations, and every file an install may touch.

## If you want to build on it

**[`SUBSTRATE_FOR_DEVELOPERS.md`](SUBSTRATE_FOR_DEVELOPERS.md)** is for developers who are evaluating MOOTx01, embedding it in an app, or connecting to it through ARIA. It has thirteen short sections, one per layer, each naming the technique and the kit that uses it. That is enough to build on MOOTx01 with confidence. It is not enough to maintain it.

**[`SDK_QUICKSTART.md`](SDK_QUICKSTART.md)** is the hands-on companion. It adds the libraries to a project and runs the basic loop: open an estate, file a memory, get it back, in Swift and in Rust. The example comes straight from the kit tests, so it works as written. The repository's [`SDK.MD`](../../SDK.MD) shows which public SDK repository holds each package.

**[`SUBSTRATE_FOR_MAINTAINERS.md`](SUBSTRATE_FOR_MAINTAINERS.md)** covers the same thirteen layers in more depth, for people who port, maintain, or contribute to the kits. Each section answers three questions: what it is, why we chose it, and where it lives in the code. It adds failure modes, performance numbers, and conformance notes.

## Where to go next

- **To build on MOOTx01:** read [`SDK.MD`](../../SDK.MD) for the public SDK repositories, then [`SDK_QUICKSTART.md`](SDK_QUICKSTART.md), then the kit specs in [`../reference/`](../reference/).
- **To run the installed product:** read [`INSTALLING_MOOTX01.md`](INSTALLING_MOOTX01.md), [`OBSIDIAN_VAULT.md`](OBSIDIAN_VAULT.md), and the dashboard guide in [`../../apps/moot-mgr/README.md`](../../apps/moot-mgr/README.md).
- **To maintain or port the substrate:** start with [`../engineering/`](../engineering/), then read the record of how we chose kernels and architecture in [`../decisions/`](../decisions/).
- **To understand why it is designed this way:** read [`../concepts/`](../concepts/) for the overall map, the core definitions, the case studies, and the paper.

## How these pages are kept

These pages do not carry version numbers or dates in their names. They are meant to stay correct as MOOTx01 changes, so when something changes we rewrite the page in place.
