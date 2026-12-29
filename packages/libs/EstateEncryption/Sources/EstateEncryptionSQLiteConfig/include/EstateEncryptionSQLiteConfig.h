#ifndef ESTATE_ENCRYPTION_SQLITE_CONFIG_H
#define ESTATE_ENCRYPTION_SQLITE_CONFIG_H

#include <sqlite3.h>

/* Fixed-arity access to SQLCipher's variadic DQS configuration API for Swift.
 * The target is not a package product; no application-facing API is added. */
int ee_sqlite_disable_dqs(sqlite3 *db, int operation, int *effective);

#endif
