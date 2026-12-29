//! `PostgresStorage`'s inherent methods: construction, the base row store and the pool checkout.

use super::*;

impl PostgresStorage {
    #[cfg(test)]
    pub(crate) fn cache_invalidator_probe(&self) -> Option<crate::cache_invalidator::InvalidatorProbe> {
        self.invalidator.as_ref().map(|runner| runner.probe())
    }

    pub(super) fn base_row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RedactingRowStore {
            inner: Arc::new(PgRowStore {
                pool: self.pool.clone(),
                schema: self.schema.clone(),
                observers: self.observers.clone(),
                encryption_config: self.config.encryption_config.clone(),
                skip_summary_sink: self.skip_summary_sink.clone(),
            }),
            forms: self.pool.secret_forms.clone(),
        })
    }

    /// Construct a PostgresStorage from a Postgresql backend configuration.
    /// No connections are opened here; the pool creates them lazily on first
    /// checkout.
    pub fn new(config: EstateConfiguration) -> StorageResult<Self> {
        let (conn_str, pool_size, connection_timeout_secs, idle_timeout_secs) =
            match &config.backend {
                BackendConfiguration::Postgresql {
                    connection_string,
                    pool_size,
                    connection_timeout_secs,
                    idle_timeout_secs,
                } => (
                    connection_string.clone(),
                    *pool_size,
                    *connection_timeout_secs,
                    *idle_timeout_secs,
                ),
                _ => {
                    return Err(StorageError::BackendError {
                        underlying: "PostgresStorage requires a Postgresql backend configuration"
                            .into(),
                    })
                }
            };
        // One database is one estate (SPEC I-9a), as one file is one
        // estate on SQLite: the connection string names the estate and its
        // tables live in the fixed ESTATE_SCHEMA_NAME schema, so every open
        // of this database reaches the same data. `config.estate_id` is not
        // read. The pool creates the schema if absent and pins it on every
        // new connection (see Pool::open_connection).
        let mut storage = PostgresStorage {
            config,
            pool: Arc::new(Pool::new(
                conn_str,
                ESTATE_SCHEMA_NAME.to_string(),
                pool_size,
                connection_timeout_secs,
                idle_timeout_secs,
            )),
            schema: Arc::new(Mutex::new(SharedSchema { schema: None })),
            observers: Arc::new(ObserverRegistry::default()),
            dataset_schemas: Arc::new(Mutex::new(HashMap::new())),
            cache: None,
            invalidator: None,
            skip_summary_sink: Arc::new(Mutex::new(None)),
        };
        if storage.config.cache_config.enabled {
            let cache = Arc::new(CachingRowStore::new(storage.base_row_store(), storage.config.cache_config.clone()));
            let observers = storage.observers.clone();
            let (subscription_id, receiver) = observers.observe_all();
            storage.invalidator = Some(crate::cache_invalidator::CacheInvalidatorRunner::start(
                &cache, receiver, move || observers.unsubscribe_all(subscription_id),
            ));
            storage.cache = Some(cache);
        }
        Ok(storage)
    }

    /// Check out a connection from the pool. Returns a PooledClient that
    /// automatically returns the connection on drop.
    pub(super) fn checkout(&self) -> StorageResult<PooledClient> {
        self.pool.checkout()
    }
}
