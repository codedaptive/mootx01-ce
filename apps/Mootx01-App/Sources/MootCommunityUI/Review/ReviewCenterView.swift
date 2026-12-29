import SwiftUI

// MARK: - ReviewCenterView  (Complete Review Center)
//
// macOS SwiftUI surface for the Review Center feature.
// Driven entirely by ReviewCenterModel — no business logic here.
// All display strings go through String(localized:) per the Community
// localization rule (zero literal UI copy in views).

// MARK: - ReviewCenterView

/// The top-level Review Center view.  Contains a dashboard list and pushes
/// into per-mode session views.  Hosted by CommunityOperationsWorkspaceView.
public struct ReviewCenterView: View {
    @Bindable private var model: ReviewCenterModel

    public init(model: ReviewCenterModel) {
        self.model = model
    }

    public var body: some View {
        NavigationStack {
            ReviewDashboardView(model: model)
                .navigationTitle(String(localized: "Review Center"))
        }
        .task {
            await model.loadDashboard()
        }
    }
}
