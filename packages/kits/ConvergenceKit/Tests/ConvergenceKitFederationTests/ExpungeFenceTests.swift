// ExpungeFenceTests.swift
//
// The Federation expunge fence (S-259). A fence is a durable (table, row key) entry in
// `_fed_outbound_fence`, written by `OutboundFenceStore.fenceEntries` in the caller's
// transaction. Once a key is fenced, no outbound enqueue path appends it: the observer, and
// both `FedOutboxStore.append` overloads, check the fence in the same transaction as the append.
// A push re-checks the fence before each peer handoff, drops fenced records from the batch, and
// deletes their queued rows. A fence read or delete error fails the push or the append.
//
// The gates pin: a notification held until after the erasure is never queued or sent; a batch
// built before the erasure is filtered at its handoff; a local scrub update does not enqueue; the
// fence survives a reopen; a new key syncs; the fence matches either UUID spelling, chunks above
// 900 keys and rolls back with its transaction; the v7 to v8 migration keeps queued rows.
//
// Observer barriers. An observed write is awaited through the outbound authorizer, which the
// observer calls before its enqueue transaction, and then `disable()`, which waits for the
// observer to finish. A gate that held the observer inside its enqueue transaction would also
// block the erasure's own transaction (InMemory transactions are exclusive), so the gates that
// hold inside a transaction hold a read the erasure does not need and run the erasure from a task.
//
// Rust twins carry the same names in snake_case, with the expunge_fence_ prefix.
//
// The suite's tests are in the ExpungeFenceTests+<Behaviour>.swift extensions. Its helpers are in
// ExpungeFenceFixtures.swift, ExpungeFenceStoreQueries.swift, ExpungeFenceExpectations.swift,
// ExpungeFenceAuthorizer.swift, ExpungeFenceLatch.swift, ExpungeFenceRelay.swift,
// fencePredicateBindings.swift, ExpungeFenceTests+Fixtures.swift and FedOutboxEntry+AppendTo.swift.

import Testing

@Suite("Federation expunge fence: a fenced key is never enqueued, never sent, and survives restart")
struct FederationExpungeFenceTests {}
