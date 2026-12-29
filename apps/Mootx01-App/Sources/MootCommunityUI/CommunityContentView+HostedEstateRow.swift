import MootCommunityGateway
import SwiftUI

extension CommunityContentView {
    func hostedEstateRow(_ estate: HostedEstate, isDefault: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(estate.estateName)
                    .font(.headline)
                if isDefault {
                    Text(CommunityHostedEstatesPresentation.defaultBadge)
                        .font(.caption)
                        .padding(.horizontal, 6)
                        .padding(.vertical, 2)
                        .background(.quaternary, in: Capsule())
                }
            }
            Text(CommunityHostedEstatesPresentation.mountLabel(estate.mountState))
            Text(CommunityHostedEstatesPresentation.dutyLabel(estate.dutyState))
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .textSelection(.enabled)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(CommunityHostedEstatesPresentation.rowAccessibilityLabel(estate, isDefault: isDefault))
    }
}
