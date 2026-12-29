//! `llmlingua_decode_tokens`: WordPiece cleanup per token.

use super::llm_lingua_tokenizer_family::LLMLinguaTokenizerFamily;

/// Hugging Face fast WordPiece cleanup is applied per token before concatenation.
pub fn llmlingua_decode_tokens(tokens:&[String],family:LLMLinguaTokenizerFamily)->String {
    tokens.iter().enumerate().map(|(index,source)|match family {
        LLMLinguaTokenizerFamily::WordPiece=> {
            let mut token=if index==0 {source.clone()} else if let Some(tail)=source.strip_prefix("##") {tail.into()} else {format!(" {source}")};
            for (before,after) in [(" .","."),(" ?","?"),(" !","!"),(" ,",","),(" ' ","'"),
                (" n't","n't"),(" 'm","'m"),(" do not"," don't"),(" 's","'s"),(" 've","'ve"),(" 're","'re")] {
                token=token.replace(before,after);
            }
            token
        },
        LLMLinguaTokenizerFamily::SentencePiece=>source.replace('▁',if index==0 {""} else {" "}),
    }).collect::<String>()
}
