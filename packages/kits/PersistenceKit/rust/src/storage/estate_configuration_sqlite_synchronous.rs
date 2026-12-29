use super::{EstateConfiguration, SqliteSynchronous};

impl EstateConfiguration {
    pub fn with_sqlite_synchronous(mut self, level: SqliteSynchronous) -> Self {
        self.sqlite_synchronous = level;
        self
    }

    pub fn sqlite_synchronous(&self) -> SqliteSynchronous {
        self.sqlite_synchronous
    }
}

#[cfg(test)]
#[path = "estate_configuration_sqlite_synchronous_tests.rs"]
mod tests;
