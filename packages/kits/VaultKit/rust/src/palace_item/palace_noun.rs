/// Which mootx01 noun a [`PalaceItem`] carries. Drives the mapper's tool
/// choice, the response parser's id key, the verify strategy, and per-noun
/// report counts. Serialized as lowerCamelCase: `drawer`, `tunnel`, `kgFact`,
/// `diaryEntry`.
///
/// [`PalaceItem`]: crate::palace_item::PalaceItem
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PalaceNoun {
    #[serde(rename = "drawer")]
    Drawer,
    #[serde(rename = "tunnel")]
    Tunnel,
    #[serde(rename = "kgFact")]
    KgFact,
    #[serde(rename = "diaryEntry")]
    DiaryEntry,
}
