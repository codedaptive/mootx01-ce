//! The counts an estate status reports, taken by SQL COUNT through the row
//! store instead of by loading rows. Loading every drawer to count them would
//! cost O(estate) per call.

mod drawer_status_counts;
mod kg_fact_status_counts;
mod tunnel_state_counts;
mod count_tunnel_states;

pub(crate) use self::count_tunnel_states::count_tunnel_states;
pub use self::drawer_status_counts::DrawerStatusCounts;
pub use self::kg_fact_status_counts::KGFactStatusCounts;
pub use self::tunnel_state_counts::TunnelStateCounts;
