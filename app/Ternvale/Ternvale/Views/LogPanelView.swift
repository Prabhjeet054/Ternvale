import SwiftUI

struct LogPanelView: View {
    let text: String
    let path: URL?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 8) {
                Image(systemName: "doc.text")
                    .foregroundStyle(.secondary)
                    .accessibilityHidden(true)
                Text("log.host")
                    .font(.subheadline.weight(.semibold))
                    .ternvaleA11y(label: "log.host", hint: "log.host.hint")
                if let path {
                    Text(path.lastPathComponent)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                        .truncationMode(.middle)
                }
                Spacer()
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 8)
            ScrollView {
                ScrollViewReader { proxy in
                    Text(text.isEmpty ? " " : text)
                        .font(.system(.caption, design: .monospaced))
                        .textSelection(.enabled)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(10)
                        .id("bottom")
                        .onChange(of: text) { _, _ in
                            proxy.scrollTo("bottom", anchor: .bottom)
                        }
                }
            }
            .background(TernvaleTheme.logBackground)
        }
        .frame(minHeight: 120, idealHeight: 150, maxHeight: 200)
        .background(.bar)
    }
}
