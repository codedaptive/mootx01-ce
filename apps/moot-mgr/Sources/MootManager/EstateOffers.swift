// EstateOffers.swift
//
// What the latest estate lifecycle state the manager read from the daemon
// offered: its recovery choice ids and its migration plan id. The recover and
// migrate routes (MOOT_MGR_SPEC §17, feature 2) accept only these, because a
// recovery choice may destroy data and a plan id names one migration of one
// estate.
//
// `generation` counts estate writes begun; `writesInFlight` counts those not
// yet finished. A write clears the offers and moves to a new generation before
// its call, and when it finishes records its own reply only if no later write
// began. A lifecycle read takes `readToken` before its call (the generation when
// no write is in flight, else nil) and records only when that token is not nil,
// no write is in flight when it records, and the generation is still the token.
// So a read records only a state no estate write overlapped.

import Foundation

/// The recovery choices and migration plan the latest estate lifecycle state
/// offered, the count of estate writes begun, and how many are still running.
struct EstateOffers: Equatable, Sendable {
    let choiceIDs: Set<String>
    let planID: String?
    let generation: Int
    let writesInFlight: Int

    /// Nothing offered, at generation 0 with no write in flight: no choice or
    /// plan is accepted until a lifecycle state offers one.
    init() {
        self.init(choiceIDs: [], planID: nil, generation: 0, writesInFlight: 0)
    }

    private init(choiceIDs: Set<String>, planID: String?, generation: Int, writesInFlight: Int) {
        self.choiceIDs = choiceIDs
        self.planID = planID
        self.generation = generation
        self.writesInFlight = writesInFlight
    }

    /// What a lifecycle read takes before its call and passes to `recording`
    /// as `readAt`: the generation when no estate write is in flight, else nil,
    /// so a read that starts during a write never records.
    var readToken: Int? {
        writesInFlight == 0 ? generation : nil
    }

    /// Nothing offered, at the next generation, with one more write in flight.
    /// The write passes this new `generation` to `finishingWrite` as `startedAt`.
    func startingWrite() -> EstateOffers {
        EstateOffers(choiceIDs: [], planID: nil, generation: generation + 1, writesInFlight: writesInFlight + 1)
    }

    /// One write fewer in flight. When `startedAt` is still the generation (no
    /// later write began), the choices and plan `lifecycle` offers (nothing for
    /// nil or a variant without them); otherwise the current offers, which a
    /// later write decides.
    func finishingWrite(_ lifecycle: EstateLifecyclePayload?, startedAt: Int) -> EstateOffers {
        let finished = EstateOffers(choiceIDs: choiceIDs, planID: planID, generation: generation,
                                    writesInFlight: writesInFlight - 1)
        return startedAt == generation ? finished.offering(lifecycle) : finished
    }

    /// When `readAt` is not nil, no write is in flight and `readAt` is still
    /// the generation, the choices and plan `lifecycle` offers (nothing for nil
    /// or a variant without them); otherwise these offers unchanged, because a
    /// write overlapped the read.
    func recording(_ lifecycle: EstateLifecyclePayload?, readAt: Int?) -> EstateOffers {
        guard let readAt, writesInFlight == 0, readAt == generation else { return self }
        return offering(lifecycle)
    }

    /// Whether `id` is one of the offered choice ids, exactly as the daemon
    /// spelled it.
    func offersChoice(_ id: String) -> Bool {
        choiceIDs.contains(id)
    }

    /// Whether the offered plan id reads as a UUID equal to `id`; false when no
    /// plan is offered or its id is not a UUID.
    func offersPlan(_ id: UUID) -> Bool {
        planID.flatMap(UUID.init(uuidString:)) == id
    }

    private func offering(_ lifecycle: EstateLifecyclePayload?) -> EstateOffers {
        EstateOffers(choiceIDs: Set(lifecycle?.choices?.map(\.id) ?? []), planID: lifecycle?.plan?.id,
                     generation: generation, writesInFlight: writesInFlight)
    }
}
