// codechi:test zut
use super::{DutyModelOutcome, DutyModelPhase, DutyPaid, DutyRunOutput, DutyWork};
use crate::brain::foreground_gate::ForegroundGate;
use crate::coordinator::GeniusLocusKitError;
use crate::signal_read::SignalReadError;

fn assert_send<T: Send>() {}

#[test]
fn duty_work_and_run_output_are_send() {
    assert_send::<DutyWork>();
    assert_send::<DutyRunOutput>();
}

#[test]
fn duty_model_phase_run_rows() {
    let rows: Vec<(&str, DutyModelPhase, bool, &str)> = vec![
        ("a busy gate gives way before any model work", DutyModelPhase::SpanEncode(Ok(None)), true, "paid:0:gave-way"),
        ("a failed span preparation reaches commit", DutyModelPhase::SpanEncode(Err("read".into())), false, "span-err:read"),
        ("no span work reaches commit as no batch", DutyModelPhase::SpanEncode(Ok(None)), false, "span-none"),
        ("a claim settled as paid is not yielded while busy",
            DutyModelPhase::Paid(DutyPaid { units: 1, advanced: true, ..DutyPaid::default() }), true, "paid:1"),
        ("no subject producer reaches commit as no batch", DutyModelPhase::SubjectBackfill(Ok(None)), false, "subject-none"),
        ("a busy gate gives way before any subject producer call", DutyModelPhase::SubjectBackfill(Ok(None)), true, "paid:0:gave-way"),
        ("a failed subject preparation reaches commit", DutyModelPhase::SubjectBackfill(Err(
            GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), false, "subject-err"),
        ("a failed root rebuild claim reaches commit", DutyModelPhase::RootRebuild(Err(
            GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), false, "root-claim-err"),
        ("a busy gate gives way before a root rebuild claim", DutyModelPhase::RootRebuild(Err(
            GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), true, "paid:0:gave-way"),
        ("facts preparation error yields while busy", DutyModelPhase::FactsBackfill(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), true, "paid:0:gave-way"),
        ("facts preparation error reaches commit", DutyModelPhase::FactsBackfill(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), false, "facts-err"),
        ("anomaly preparation error yields while busy", DutyModelPhase::AnomalySweep(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() }), 0), true, "paid:0:gave-way"),
        ("anomaly preparation error reaches commit", DutyModelPhase::AnomalySweep(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() }), 0), false, "anomaly-err"),
        ("room preparation error yields while busy", DutyModelPhase::RoomTopics(Err(SignalReadError::Underlying("read".into()))), true, "paid:0:gave-way"),
        ("room preparation error reaches commit", DutyModelPhase::RoomTopics(Err(SignalReadError::Underlying("read".into()))), false, "room-err"),
        ("wing preparation error yields while busy", DutyModelPhase::WingLexicon(Err(SignalReadError::Underlying("read".into()))), true, "paid:0:gave-way"),
        ("wing preparation error reaches commit", DutyModelPhase::WingLexicon(Err(SignalReadError::Underlying("read".into()))), false, "wing-err"),
        ("chest preparation error yields while busy", DutyModelPhase::ChestRebin(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), true, "paid:0:gave-way"),
        ("chest preparation error reaches commit", DutyModelPhase::ChestRebin(Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: "read".into() })), false, "chest-err"),
        ("lattice preparation error yields while busy", DutyModelPhase::LatticeScore(Err("read".into())), true, "paid:0:gave-way"),
        ("provider train does not yield while busy", DutyModelPhase::ProviderTrain(Err("read".into())), true, "provider-err:read"),
        ("provider train preparation error reaches commit", DutyModelPhase::ProviderTrain(Err("read".into())), false, "provider-err:read"),
        ("lattice preparation error reaches commit", DutyModelPhase::LatticeScore(Err("read".into())), false, "lattice-err"),
    ];
    for (name, phase, busy, expected) in rows {
        let gate = ForegroundGate::default();
        let ticket = busy.then(|| gate.enter());
        let outcome = match phase.run(&gate) {
            DutyModelOutcome::ChestRebin(Err(_)) => "chest-err".to_string(),
            DutyModelOutcome::ChestRebin(Ok(_)) => "chest-ran".to_string(),
            DutyModelOutcome::LatticeScore(Err(_)) => "lattice-err".to_string(),
            DutyModelOutcome::LatticeScore(Ok(_)) => "lattice-ran".to_string(),
            DutyModelOutcome::SpanEncode(Err(error)) => format!("span-err:{error}"),
            DutyModelOutcome::SpanEncode(Ok(None)) => "span-none".to_string(),
            DutyModelOutcome::SpanEncode(Ok(Some(_))) => "span-ran".to_string(),
            DutyModelOutcome::FactExtraction(_) => "fact".to_string(),
            DutyModelOutcome::SubjectBackfill(Ok(None)) => "subject-none".to_string(),
            DutyModelOutcome::SubjectBackfill(Ok(Some(_))) => "subject-ran".to_string(),
            DutyModelOutcome::SubjectBackfill(Err(_)) => "subject-err".to_string(),
            DutyModelOutcome::RetrainYielded(_) => "retrain-yielded".to_string(),
            DutyModelOutcome::RetrainBasis(_) => "retrain-ran".to_string(),
            DutyModelOutcome::ProviderTrain(Err(error)) => format!("provider-err:{error}"),
            DutyModelOutcome::ProviderTrain(Ok(_)) => "provider-ran".to_string(),
            DutyModelOutcome::RootRebuild(Err(_)) => "root-claim-err".to_string(),
            DutyModelOutcome::RootRebuild(Ok(ran)) => match ran.result {
                Ok(()) => "root-rebuilt".to_string(),
                Err(error) => format!("root-err:{error}"),
            },
            DutyModelOutcome::FactsBackfill(Err(_)) => "facts-err".to_string(),
            DutyModelOutcome::FactsBackfill(Ok(_)) => "facts-ran".to_string(),
            DutyModelOutcome::AnomalySweep(Err(_)) => "anomaly-err".to_string(),
            DutyModelOutcome::AnomalySweep(Ok(_)) => "anomaly-ran".to_string(),
            DutyModelOutcome::RoomTopics(Err(_)) => "room-err".to_string(),
            DutyModelOutcome::RoomTopics(Ok(_)) => "room-ran".to_string(),
            DutyModelOutcome::WingLexicon(Err(_)) => "wing-err".to_string(),
            DutyModelOutcome::WingLexicon(Ok(_)) => "wing-ran".to_string(),
            DutyModelOutcome::Paid(paid) => format!("paid:{}{}", paid.units, if paid.gave_way { ":gave-way" } else { "" }),
        };
        drop(ticket);
        assert_eq!(outcome, expected, "{name}");
    }
}
