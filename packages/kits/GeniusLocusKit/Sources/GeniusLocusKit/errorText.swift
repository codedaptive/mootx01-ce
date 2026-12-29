import Foundation

package func errorText(_ error: any Error) -> String {
    (error as? any CustomStringConvertible)?.description ?? error.localizedDescription
}
