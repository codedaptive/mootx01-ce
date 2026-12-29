#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RuntimeCapability { pub package_id:String,pub task_kind:String,pub supported:bool,
    pub eligibility_reason:Option<String>,pub configured:bool,pub lazy_ready:bool }
