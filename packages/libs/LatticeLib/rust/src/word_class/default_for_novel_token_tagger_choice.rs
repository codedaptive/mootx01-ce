// word_class/default_for_novel_token_tagger_choice.rs — NovelTokenTaggerChoice's default, the HMM tagger.

use super::NovelTokenTaggerChoice;

impl Default for NovelTokenTaggerChoice {
    fn default() -> Self {
        NovelTokenTaggerChoice::Hmm
    }
}
