import Foundation

func spanArtifactName(for modelID: String) -> String {
    switch modelID {
    case "arctic-embed-s-w60": "ArcticEmbedS"
    case "minilm-l6-v2-w60": "MiniLM-L6-v2"
    default: modelID
    }
}
