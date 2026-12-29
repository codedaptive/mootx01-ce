use crate::ListRefusalClass;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRefusal {
    pub list: &'static str,
    pub class: ListRefusalClass,
    pub error: String,
}
