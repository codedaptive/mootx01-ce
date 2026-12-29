#include "PersistenceKitSQLiteConfig.h"

int persistencekit_sqlite_disable_dqs(sqlite3 *db) {
    int rc = sqlite3_db_config(db, SQLITE_DBCONFIG_DQS_DML, 0, (int *)0);
    if (rc != SQLITE_OK) {
        return rc;
    }
    return sqlite3_db_config(db, SQLITE_DBCONFIG_DQS_DDL, 0, (int *)0);
}

int persistencekit_sqlite_read_dqs(sqlite3 *db, int *dml, int *ddl) {
    /* A negative setting queries the connection without changing its flags. */
    int rc = sqlite3_db_config(db, SQLITE_DBCONFIG_DQS_DML, -1, dml);
    if (rc != SQLITE_OK) {
        return rc;
    }
    return sqlite3_db_config(db, SQLITE_DBCONFIG_DQS_DDL, -1, ddl);
}

int persistencekit_sqlite_set_no_ckpt_on_close(sqlite3 *db, int on) {
    /* Any non-zero `on` sets the flag; the readback pointer is not needed. */
    return sqlite3_db_config(db, SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, on ? 1 : 0, (int *)0);
}
