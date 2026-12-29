// Drawer.swift
//
// NeuronKit's public name for the substrate's drawer row, the row type `hybridRecall` (HybridRecall.swift) returns.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

// Re-export the substrate's `Drawer` value type through NeuronKit so
// callers and tests reference one canonical name. The aliasing is
// cosmetic — `LocusKit.Drawer` remains the storage truth — but it
// keeps NeuronKit's public surface module-coherent and avoids forcing
// every caller to import LocusKit just to spell the row type the
// reasoning surface returns.
public typealias Drawer = LocusKit.Drawer
