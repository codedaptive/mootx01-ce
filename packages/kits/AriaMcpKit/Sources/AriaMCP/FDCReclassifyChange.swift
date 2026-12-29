/// One candidate change identified during the classify scan.
struct FDCReclassifyChange {
    let id: String
    let oldCode: String
    let oldQID: String?
    let newCode: String
    let newQID: String?
}
