//! `MootManager`'s topology default view: the getter and the gated setter.

use super::{ManagerError, MootManager};
use crate::manager_prefs::ManagerPrefs;
use crate::topology_default_view::TopologyDefaultView;

impl MootManager {
    /// The dashboard's default topology view id.
    pub fn topology_default_view(&self) -> &'static str {
        self.topology_default_view
    }

    /// Set the default topology view (the gated `topology/default-view` verb). An unknown
    /// id is refused with `UnknownTopologyView` and nothing changes; a known one applies
    /// at once and is persisted to the prefs sidecar, keeping its other keys, best effort
    /// as `set_retention`. Needs no open store.
    pub fn set_topology_default_view(&mut self, id: &str) -> Result<(), ManagerError> {
        if !TopologyDefaultView::is_known(id) {
            return Err(ManagerError::UnknownTopologyView);
        }
        self.topology_default_view = TopologyDefaultView::resolve(Some(id));
        ManagerPrefs::update(&ManagerPrefs::path_for(&self.config.store_path), |prefs| {
            prefs.topology_default_view = Some(id.to_string());
        });
        Ok(())
    }
}
