//! Separate, source-exact attribution for a short supporting quote. A proof is
//! never an instruction to concatenate excerpts or waive object grounding.
use crate::FactSourceSpan;
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct SourceAttributionProof {
    pub speaker:String,
    pub header_span:FactSourceSpan,
    pub evidence_span:FactSourceSpan,
    pub source_digest:String,
}
impl SourceAttributionProof {
    pub fn digest_source(source:&str)->String {format!("{:x}",Sha256::digest(source.as_bytes()))}
    pub fn create_in_chunk(source:&str,quote:&str,speaker:&str,source_digest:&str,chunk_span:&FactSourceSpan)->Option<Self>{
        if quote.is_empty()||quote.chars().count()>600
            || chunk_span.end.checked_sub(chunk_span.start)!=Some(source.chars().count())
            || chunk_span.end_utf8_byte.checked_sub(chunk_span.start_utf8_byte)!=Some(source.len())
            || source_digest.len()!=64 || !source_digest.bytes().all(|c|c.is_ascii_hexdigit()) {return None;}
        let hits:Vec<_>=source.match_indices(quote).collect();if hits.len()!=1{return None;}
        let (start,_)=hits[0];let end=start+quote.len();
        let headers=headers(source);
        let enclosed:Vec<_>=headers.iter().filter(|(at,_,_)|*at>start&&*at<end).collect();
        let (header_start,header_end,label)=if enclosed.is_empty(){
            headers.iter().rev().find(|(at,_,_)|*at<=start)?
        }else{
            if enclosed.len()!=1 || (start>0 && source.as_bytes()[start-1]!=b'\n') {return None;}
            let header=enclosed[0];
            if !governing_date_prefix(&source[start..header.0]) || header.1>=end
                || source[header.1..end].trim().is_empty() {return None;}
            header
        };
        if *label!=speaker{return None;}
        let span=|a:usize,b:usize|FactSourceSpan{start:chunk_span.start+source[..a].chars().count(),end:chunk_span.start+source[..b].chars().count(),start_utf8_byte:chunk_span.start_utf8_byte+a,end_utf8_byte:chunk_span.start_utf8_byte+b};
        Some(Self{speaker:speaker.into(),header_span:span(*header_start,*header_end),evidence_span:span(start,end),source_digest:source_digest.into()})
    }
    pub fn validates_source(&self,source:&str,subject:&str,evidence:&str)->bool{
        let digest=Self::digest_source(source);
        self.validates_chunk(source,subject,evidence,&digest,&FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()})
    }
    pub(crate) fn validates_chunk(&self,source:&str,subject:&str,evidence:&str,digest:&str,span:&FactSourceSpan)->bool{
        if self.source_digest!=digest||self.source_digest.len()!=64||!self.source_digest.bytes().all(|c|c.is_ascii_hexdigit())||subject.trim().is_empty()||evidence.chars().count()>600{return false;}
        let Some(expected)=Self::create_in_chunk(source,evidence,&self.speaker,digest,span)else{return false;};
        &expected==self
    }
}
// Deliberately narrow: one immediate ISO date line, not arbitrary prose that
// merely resembles metadata. No date interpretation or inferred anchor occurs.
fn governing_date_prefix(prefix:&str)->bool {
    let Some(line)=prefix.strip_suffix('\n')else{return false;};
    let line=line.strip_suffix('\r').unwrap_or(line);
    let Some(date)=line.strip_prefix("Date: ")else{return false;};
    let b=date.as_bytes();
    b.len()==10 && b[4]==b'-' && b[7]==b'-'
        && b.iter().enumerate().all(|(i,c)|i==4||i==7||c.is_ascii_digit())
        && ("01"..="12").contains(&&date[5..7]) && ("01"..="31").contains(&&date[8..10])
}
fn headers(source:&str)->Vec<(usize,usize,&str)>{
    let mut found=Vec::new();let mut offset=0;
    for line in source.split_inclusive('\n'){
        if let Some((raw_label,_))=line.split_once(':') {
            // French typography permits a space before the colon. Keep the
            // exact delimiter offset; trimming must not shorten the proof.
            let label=raw_label.trim_end_matches([' ', '\u{00a0}']);
            if !label.is_empty()&&label==label.trim()&&label.len()<=80&&label.split_whitespace().count()<=4
                &&label.chars().all(|c|c.is_alphabetic()||c==' '||c=='-'||c=='_')
                &&!["date","context","attribution","time","fecha","datum","recommendations","suggestions","options","recommendation","recomendaciones","sugerencias","recommandations","empfehlungen","vorschläge"].contains(&label.to_lowercase().as_str()) {found.push((offset,offset+raw_label.len()+1,label));}
        }
        offset+=line.len();
    }found
}
#[cfg(test)]
mod tests;
