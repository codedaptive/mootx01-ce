// drawerStoreLog.swift
//
// `drawerStoreLog`: the OSLog logger DrawerStore writes to.

import OSLog
import MootProductIdentity

let drawerStoreLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "LocusKit")
