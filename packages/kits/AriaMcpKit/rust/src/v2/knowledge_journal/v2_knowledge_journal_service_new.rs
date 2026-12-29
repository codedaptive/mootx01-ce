//! `impl V2KnowledgeJournalService`: the constructor.

use super::V2KnowledgeJournalService;

impl<A,L> V2KnowledgeJournalService<A,L>{pub fn new(authority:A,lower:L)->Self{Self{authority,lower}}}
