/// A type the receive entry point decodes. It names the received document it
/// is, so `ReceivedJSON` knows that document's positions. A new received type
/// conforms here. A field added to any received type, nested types included,
/// is classified in `ReceivedJSON`: a dictionary field in
/// `dictionaryPositions`, an identifier in `identifierPositions`, an integer
/// in `integerPositions`, text in `textPositions`, a real number in
/// `numberPositions` (`ReceivedDocumentPositionTests` fails until it is).
protocol ReceivedDocument: Decodable {
    static var receivedDocument: ReceivedJSON.Document { get }
}
