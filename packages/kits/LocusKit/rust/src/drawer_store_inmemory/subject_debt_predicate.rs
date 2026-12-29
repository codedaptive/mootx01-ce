//! `subject_debt_predicate`.
use super::*;

pub(super) fn subject_debt_predicate(pipelines: &[String], refused_by: Option<&str>) -> StoragePredicate {
    let null_subject = match refused_by {
        Some(pipeline) => StoragePredicate::And(vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject")),
            StoragePredicate::Or(vec![
                StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject_pipeline_version")),
                StoragePredicate::Neq(
                    Column::new(T_DRAWERS, "subject_pipeline_version"),
                    TypedValue::Text(crate::drawer_store::subject_refused_marker(pipeline)),
                ),
            ]),
        ]),
        None => StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject")),
    };
    let mut subject_clauses: Vec<StoragePredicate> = vec![null_subject];
    for pipeline in pipelines {
        subject_clauses.push(StoragePredicate::Eq(
            Column::new(T_DRAWERS, "subject_pipeline_version"),
            TypedValue::Text(pipeline.clone()),
        ));
    }
    StoragePredicate::And(vec![
        StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
        StoragePredicate::Neq(
            Column::new(T_DRAWERS, "content"),
            TypedValue::Text(String::new()),
        ),
        StoragePredicate::BitmaskNone {
            column: Column::new(T_DRAWERS, "operationalBitmap"),
            mask: DrawerFeatureFlags::SUBJECT_NOT_SUBJECT,
        },
        StoragePredicate::Or(subject_clauses),
    ])
}
