# LocusKit

LocusKit provides Swift and Rust implementations of a single knowledge estate.

LocusKit provides spatial memory, knowledge graph facts, typed bitmaps, estate operations and an audit trail. Storage is supplied through PersistenceKit.

## Standalone value

Use LocusKit to build:
- **One estate**: open or create a single `Estate`, capture content, recall by intent, withdraw, mutate, audit
- **A spatial memory system**: wings, rooms, drawers, typed tunnels, knowledge graph facts
- **A private typed knowledge store**: bitmap-indexed content with provenance, trust, sensitivity, and full mutation history

LocusKit is the right kit when you need exactly one estate. For coordinating multiple estates, composing with vector search and RAG, or running the Brain layer across estates, use GeniusLocusKit.

## What this kit provides

- **Estate data:** drawers, tunnels, knowledge graph facts, diary entries and an estate manifest
- **Typed bitmaps:** adjective, operational and provenance layouts
- **One Estate actor:** `Estate.open`, `Estate.create`, `capture`, `recall`, `withdraw`, `mutate`, `expunge`, `reanchor`, `learn`, `propose`, `associate`
- **Filter algebra:** recall by state cluster, trust, sensitivity, content, room, lineage, named intent only, no raw bitmaps at the call site
- **Bitmap evaluator:** evaluates filters and applies default filtering
- **Audit enforcement:** gated mutations write to PersistenceKit's audit log
- **State and combination validation:** lifecycle transition and forbidden-combination checks

## What this kit does NOT provide

- Multiple estates or cross-estate coordination → **GeniusLocusKit**
- Embedding generation or vector search → **SynapseKit**
- Content-plus-vector RAG bundles → **CorpusKit**
- Brain layer (standing signals, daemons, matrix layer) → **GeniusLocusKit**
- AI reasoning algorithms → **NeuronKit**
- Behaviour recipes → **CognitionKit**
- MCP server → **ARIA_MCP**

## Platform

- **Swift**: macOS 27+, iOS 27+; Swift 6.2
- **Rust**: a second port with shared conformance vectors
- Storage is provided through PersistenceKit; repository-owned dependencies use local package paths.

## Key specs

- `docs/reference/LOCUSKIT_SPEC.md` at the repository root
- `docs/reference/LOCUSKIT_INTERFACE.md` at the repository root

## Scope

**Belongs here** if it touches: storage nouns, bitmap columns, DrawerStore, the single Estate actor and its verbs, Filter algebra, bitmap evaluator, audit enforcement, state/combination validation.

**Does not belong here** if it: coordinates multiple estates → GeniusLocusKit · generates embeddings → SynapseKit · bundles content+vector → CorpusKit · implements algorithms → NeuronKit · sequences workflows → CognitionKit · exposes MCP → ARIA_MCP.
