#include "EstateEncryptionSQLiteConfig.h"

int ee_sqlite_disable_dqs(sqlite3 *db, int operation, int *effective) {
    /* The integer zero disables DQS; SQLite writes the effective value back. */
    return sqlite3_db_config(db, operation, 0, effective);
}
