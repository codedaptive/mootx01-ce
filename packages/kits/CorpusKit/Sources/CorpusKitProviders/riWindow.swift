// riWindow.swift
//
// The Random Indexing co-occurrence window radius (provider: RandomIndexingProvider.swift).

/// Co-occurrence window radius: ±4 terms on each side of the target.
/// Context vectors accumulate index vectors of all terms within this
/// distance in a training document.
public let riWindow: Int = 4
