// EstateCatalog mounted estates: list, mount and unmount.

use super::EstateCatalog;
use super::EstateCatalogError;

impl EstateCatalog {
    // MARK: Mounted estates

    /// The mounted estates by name: the default (index zero) first, always,
    /// then the stored list in mount order without the default. A catalog
    /// with no stored list mounts the default alone.
    pub fn mounted(&self) -> Vec<String> {
        let default = &self.records[0].name;
        std::iter::once(default.clone())
            .chain(self.mounted_names.iter().filter(|m| *m != default).cloned())
            .collect()
    }

    /// Whether the estate with this name is mounted. The default always is.
    pub fn is_mounted(&self, name: &str) -> bool {
        self.records[0].name == name || self.mounted_names.iter().any(|m| m == name)
    }

    /// Mount a registered estate beside the default and save. Mounting an
    /// estate that is already mounted, the default included, changes nothing
    /// in the list. A transient or unregistered name is refused with
    /// `UnknownName`: only the file's estates can be mounted.
    pub fn mount(&mut self, name: &str) -> Result<(), EstateCatalogError> {
        self.require_registered(name)?;
        if !self.is_mounted(name) {
            self.mounted_names.push(name.to_string());
        }
        self.save()
    }

    /// Unmount an estate and save. The default (index zero) is refused with
    /// `CannotUnmountDefault`; an unregistered name with `UnknownName`; a
    /// registered estate that is not mounted changes nothing in the list.
    pub fn unmount(&mut self, name: &str) -> Result<(), EstateCatalogError> {
        if self.records[0].name == name {
            return Err(EstateCatalogError::CannotUnmountDefault(name.to_string()));
        }
        self.require_registered(name)?;
        self.mounted_names.retain(|m| m != name);
        self.save()
    }

    /// `UnknownName` unless a registered record carries this name. A transient
    /// record of the same name does not count.
    fn require_registered(&self, name: &str) -> Result<(), EstateCatalogError> {
        if self.registered_position(name).is_some() {
            Ok(())
        } else {
            Err(EstateCatalogError::UnknownName(name.to_string()))
        }
    }
}
