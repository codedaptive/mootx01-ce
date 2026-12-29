#ifndef PERSISTENCEKIT_SQLITE_CONFIG_H
#define PERSISTENCEKIT_SQLITE_CONFIG_H

/* The SQLCipher target dependency supplies this vendored header's include path;
 * this module must use the same engine as PersistenceKitSQLite, not system SQLite. */
#include <sqlite3.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Disable both double-quoted-string fallbacks on a live SQLCipher connection.
 * This non-variadic entry point lets Swift call sqlite3_db_config, whose variadic
 * signature Swift cannot import. Missing quoted identifiers must raise an error,
 * not become string values. Returns SQLITE_OK, or the first SQLite failure code.
 * The caller must close the connection on failure rather than use partial setup.
 */
int persistencekit_sqlite_disable_dqs(sqlite3 *db);

/**
 * Read both double-quoted-string settings without changing the live connection.
 * This non-variadic entry point exposes sqlite3_db_config readback to Swift so
 * tests can verify DML and DDL settings separately on every open path. The caller
 * supplies non-null dml and ddl output pointers. On SQLITE_OK both outputs are
 * current values (0 means disabled); otherwise returns the first failure code.
 */
int persistencekit_sqlite_read_dqs(sqlite3 *db, int *dml, int *ddl);

/**
 * Set or clear SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE on a live SQLCipher connection.
 * This non-variadic entry point lets Swift call sqlite3_db_config. With the flag
 * set (on != 0) the connection's close neither checkpoints the WAL nor deletes
 * the -wal file, so a close leaves the main file and any -wal frames as they
 * were; on == 0 restores SQLite's default checkpoint-on-close. Returns SQLITE_OK,
 * or the SQLite failure code.
 */
int persistencekit_sqlite_set_no_ckpt_on_close(sqlite3 *db, int on);

#ifdef __cplusplus
}
#endif

#endif
