import FactExtractionKit
import ModelRuntimeKit

func templateAdapterLoad(_ refusal: LoRARefusal?) -> TemplateAdapterLoad {
    switch refusal {
    case nil: .loaded
    case .adapterNotInstalled?: .notInstalled
    case let refusal?: .refused(reason: refusal.description)
    }
}
