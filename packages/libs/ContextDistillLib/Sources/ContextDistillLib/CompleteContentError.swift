// The error the complete-form reducer throws on an invalid representation.

import Foundation

public enum CompleteContentError: Error { case invalidRepresentation(String) }
