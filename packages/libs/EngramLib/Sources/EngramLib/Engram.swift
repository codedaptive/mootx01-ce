import SubstrateTypes

/// 256-bit engram: the substrate's `Fingerprint256` (four 64-bit blocks)
/// under this name. The alias adds no wrapper. The substrate owns the
/// `block0`..`block3` fields and `init(block0:block1:block2:block3:)`, so a
/// change to the substrate representation changes what `Engram` is. That is
/// a breaking change to this surface, and the alias does not hide it.
/// The substrate also owns `zero`, `wireBytes` and `init(wireBytes:)`. With
/// the block fields they are EngramLib surface through the `Engram` alias;
/// Swift reaches them under default member visibility (MemberImportVisibility,
/// SE-0444, is not enabled). The error `init(wireBytes:)` throws
/// is named `EngramLib.WireError` (EngramLib+WireError.swift).
///
/// Construct via `Engram(blocks:)` (Engram+Blocks.swift), not by reaching into the
/// underlying representation.
public typealias Engram = Fingerprint256
