// audit/log/unified_audit_value.rs — an audit field value and its wire bytes.

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum UnifiedAuditValue {
    Null,
    Bitmap(u64),
    Integer(i64),
    StringValue(String),
    Bytes(Vec<u8>),
}

impl UnifiedAuditValue {
    pub fn wire_bytes(&self) -> Vec<u8> {
        match self {
            UnifiedAuditValue::Null => vec![0x00],
            UnifiedAuditValue::Bitmap(v) => {
                let mut out = vec![0x01];
                out.extend_from_slice(&v.to_le_bytes());
                out
            }
            UnifiedAuditValue::Integer(v) => {
                let mut out = vec![0x02];
                out.extend_from_slice(&v.to_le_bytes());
                out
            }
            UnifiedAuditValue::StringValue(s) => {
                let mut out = vec![0x03];
                let bytes = s.as_bytes();
                let len = bytes.len() as u32;
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(bytes);
                out
            }
            UnifiedAuditValue::Bytes(b) => {
                let mut out = vec![0x04];
                let len = b.len() as u32;
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(b);
                out
            }
        }
    }
}
