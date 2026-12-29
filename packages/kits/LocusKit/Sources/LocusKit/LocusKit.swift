/// LocusKit — spatial memory for one estate.
///
/// This module provides the spatial primitives: drawers (verbatim
/// content), wings and rooms (nodes in the estate's containment tree),
/// tunnels (typed cross-references), and diary entries. LocusKit depends on
/// SubstrateTypes, SubstrateLib, SubstrateKernel, SubstrateML, EngramLib,
/// PersistenceKit, IntellectusLib, LatticeLib and MootProductIdentity (see
/// Package.swift). GeniusLocusKit composes on top of LocusKit, not the other
/// way around.
///
/// This file is intentionally minimal: the public types live in neighbouring
/// source files (Drawer, Tunnel, DiaryEntry, Summaries, LocusKitError,
/// DrawerStore, NodeStore).
