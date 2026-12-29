// CorpusContentID.swift
//
// The canonical public content identity.

/// The canonical public content identity the engine keys every derived row
/// by. In standalone mode this is the caller's document ID; in attached
/// mode it is the Drawer ID. One identity crosses every lane — recall
/// returns these IDs directly, with no translation join.
public typealias CorpusContentID = String
