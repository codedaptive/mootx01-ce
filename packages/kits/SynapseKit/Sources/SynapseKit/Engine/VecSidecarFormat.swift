import Foundation

// On-disk format (arch spec §4.2):
//
//   [ magic:   4 bytes  = 0x56 0x45 0x43 0x31 ("VEC1") ]
//   [ version: 2 bytes  = 0x04 0x00 (LE UInt16 0x0004) ]
//   [ kind:    1 byte   = VectorKind raw value          ]
//   [ stride:  4 bytes  (little-endian UInt32)          ]
//   [ count:   4 bytes  (little-endian UInt32)          ]
//   [ live_count: 4 bytes (little-endian UInt32)        ]
//   [ generation_count: 4 bytes (little-endian UInt32)  ]
//   [ generations: generation_count × (4B model_id_len | model_id_bytes | 8B serving_generation LE Int64),
//                  in ascending model_id order          ]
//   [ tombstone_words: 4 bytes (little-endian UInt32, number of UInt64 words) ]
//   [ tombstones: tombstone_words × 8 bytes (UInt64 LE)  ]
//   [ vectors: count × stride bytes, contiguous         ]
//   [ keys:    count × variable-length records          ]
//     Key record: 4B item_id_len | item_id_bytes
//               | 4B vector_index (LE UInt32)
//               | 4B model_id_len | model_id_bytes
//               | 4B model_version_len | model_version_bytes
//   [ model_partition_index: 4B count | (key_len | key_bytes | 4B start | 4B end) * ]
//                    the model runs, in slot order, tiling [0, count)
//                    (see `ModelPartitionEntry`)
//
// Endianness: all multi-byte integers are little-endian. This is a
// fixed, documented format choice (arch spec §4.3 byte-identity across
// Apple and Linux hosts).

// MARK: - Sidecar format constants

/// On-disk magic bytes for the .vec sidecar. "VEC1" in ASCII.
let kVecMagic: [UInt8] = [0x56, 0x45, 0x43, 0x31]

/// On-disk format version. Little-endian UInt16.
///
/// The `live_count` field (LE UInt32) follows `count`. It is written on save
/// but not used on load — on load the
/// live count is recomputed from the tombstone bitmap
/// (`ResidentVectorArray.liveCount`) so a stale or hand-written value cannot
/// corrupt search results.
///
/// Format 0x0003 carries the serving-generation stamp after `live_count`: the
/// `vector_generations` registry (model_id, serving_generation) the array was
/// built under. `VectorStore` accepts a sidecar only when the stamp equals the
/// registry it reads at open AND the live count equals the serving-generation
/// row count. The live count alone cannot tell a sidecar built from the
/// previous generation of a full reindex apart from the current one when the
/// two generations hold the same number of rows, which is the common case;
/// the stamp keeps a sidecar left by a crash between the registry flip of
/// `publishShadowGeneration` and its sidecar rebuild from serving the old
/// vectors under the new generation's name.
///
/// Format 0x0004 changes what the partition index means: model runs in slot
/// order tiling `[0, count)`, where 0x0003 stored one first-to-last span per
/// model (spans of interleaved models overlap, and a scan over a span visits
/// other models' slots). `parseSidecar` rejects a sidecar at any earlier
/// version, and a 0x0004 sidecar whose index is not the run table of its keys;
/// `load()` then starts empty and the store rebuilds the sidecar from the
/// table once, at open. The rebuild is the whole migration: it needs no
/// upgrade step.
let kVecVersion: UInt16 = 0x0004
