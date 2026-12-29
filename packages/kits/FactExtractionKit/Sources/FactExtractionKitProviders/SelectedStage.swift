/// A prefetch pass's stage (`SelectedTinyFactExtractor.prefetch`).
/// `find(pass)` runs selector pass `pass` (one finder member) only.
enum SelectedStage: Equatable { case find(Int), generate, judge }
