// brain/fact_qualification_workflow/supported_shapes.rs — the catalog shapes
// the active provider declares.

use fact_extraction_kit::FactShapeCatalog;

/// Route only catalog shapes the active provider declares. Existing full-catalog
/// providers retain the catalog's ordering and exact request scope.
pub(crate) fn supported_shapes(extractor:&dyn fact_extraction_kit::FactExtractor)->Vec<String> {
    let Some(shaped)=extractor.as_shaped() else {return FactShapeCatalog::SHAPES.iter().map(|s|s.id.into()).collect()};
    let supported=shaped.shape_capabilities().into_iter().flat_map(|capability|capability.shape_ids)
        .collect::<std::collections::BTreeSet<_>>();
    FactShapeCatalog::SHAPES.iter().filter(|shape|supported.contains(shape.id)).map(|shape|shape.id.into()).collect()
}
