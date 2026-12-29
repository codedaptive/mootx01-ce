// term_freq_table.rs: `TermFreqTable`, the term-frequency table type.

use std::collections::HashMap;

// MARK: — Term frequency table type

/// term → item_id → frequency.
pub type TermFreqTable = HashMap<String, HashMap<String, usize>>;
