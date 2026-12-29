// Default parameters (Malkov & Yashunin 2018):
//   M              = 16   (max connections per layer; 2×M at layer 0)
//   efConstruction = 100  (beam width during insert)
//   efSearch       = 50   (beam width during search)
//   seed           = 42   (SplitMix64 initial state; overridable in tests)

// The HNSW tuning constants are public.

/// Max connections per node per layer (layers 1+). Layer 0 uses `hnswM0 = 2 × hnswM`.
/// M=16 is the paper's recommended default for high-dimensional embedding spaces
/// (Malkov & Yashunin 2018 §4.1).
public let hnswM: Int = 16
