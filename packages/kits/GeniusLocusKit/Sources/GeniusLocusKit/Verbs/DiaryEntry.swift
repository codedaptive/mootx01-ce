import Foundation
import SubstrateTypes
import LocusKit

/// Diary entry re-export. The dreaming and maintenance daemons write one
/// cycle summary per run through `DreamingProposalSink.recordCycleDiary` /
/// `MaintenanceProposalSink.recordCycleDiary`.
public typealias DiaryEntry = LocusKit.DiaryEntry
