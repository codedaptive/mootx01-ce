use super::*;

impl MappedText {
    pub(super) fn new(text:&str)->Self {
        Self{text:text.into(),starts:(0..text.len()).collect(),ends:(1..=text.len()).collect()}
    }
    pub(super) fn replace(&mut self,needle:&str,replacement:&str) {
        if needle.is_empty() {return;}
        let mut cursor=0;
        while let Some(offset)=self.text[cursor..].find(needle) {
            let a=cursor+offset;let b=a+needle.len();
            let source_a=self.starts[a];let source_b=self.ends[b-1];
            self.text.replace_range(a..b,replacement);
            self.starts.splice(a..b,std::iter::repeat(source_a).take(replacement.len()));
            self.ends.splice(a..b,std::iter::repeat(source_b).take(replacement.len()));
            cursor=a+replacement.len();
        }
    }
    pub(super) fn span(&self,a:usize,b:usize,source:&str)->Result<EvidenceSpan,String> {
        if a>=b || b>self.starts.len() {return Err("invalid tokenizer offset".into());}
        let a=self.starts[a];let b=self.ends[b-1];
        if !source.is_char_boundary(a) || !source.is_char_boundary(b) {return Err("invalid source boundary".into());}
        Ok(EvidenceSpan::new(source[..a].chars().count(),source[..b].chars().count(),a,b))
    }
}
