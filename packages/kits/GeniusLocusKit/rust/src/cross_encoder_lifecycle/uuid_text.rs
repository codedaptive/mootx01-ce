// uuid_text: an estate handle's UUID as text, for the lifecycle's log lines.

use crate::EstateHandle;

pub(super) fn uuid_text(handle: &EstateHandle) -> String {
    uuid::Uuid::from_bytes(handle.estate_uuid).to_string()
}
