//! `V2KnowledgeTunnel`: one public tunnel row.

use uuid::Uuid;

#[derive(Debug,Clone,PartialEq,Eq)] pub struct V2KnowledgeTunnel {
    pub tunnel_id:Uuid,
    pub from_id:Option<Uuid>,
    pub to_id:Option<Uuid>,
    pub kind:String,
    /// Where this edge sits on the review ladder: `active`, `proposed`,
    /// `superseded` or `withdrawn`.  Dreaming and the contradiction hunt file
    /// `.proposed` edges on a timer, so a caller without this cannot tell a
    /// machine's guess from a user-confirmed link.
    pub lifecycle:String,
}
