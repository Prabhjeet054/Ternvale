import AppKit
import SwiftUI

struct UpdateBannerView: View {
    let banner: UpdateChecker.Banner
    let onDismiss: () -> Void

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text("update.new")
                    .font(.headline)
                Text("update.body \(banner.remoteVersion) \(banner.currentVersion)")
                    .font(.subheadline)
                if let notes = banner.notes, !notes.isEmpty {
                    Text(notes)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(2)
                }
            }
            Spacer()
            if let url = banner.learnMore {
                Button("update.learnMore") {
                    NSWorkspace.shared.open(url)
                }
                .ternvaleA11y(label: "update.learnMore")
            }
            Button("update.dismiss", action: onDismiss)
                .ternvaleA11y(label: "update.dismiss")
        }
        .padding(12)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(TernvaleTheme.accent.opacity(0.14))
    }
}
