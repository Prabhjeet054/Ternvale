import SwiftUI

/// Lists every file and field that would be POSTed. Send is a second explicit step.
struct CrashReportPreviewView: View {
    let payload: CrashReportPayload
    let optedIn: Bool
    var onSend: () -> Void
    var onCancel: () -> Void
    @State private var sending = false
    @State private var error: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 10) {
                Image(systemName: "exclamationmark.triangle.fill")
                    .font(.title2)
                    .foregroundStyle(.orange)
                    .accessibilityHidden(true)
                Text("crash.title")
                    .font(.title2.weight(.semibold))
            }
            Text("crash.body")
                .font(.caption)
                .foregroundStyle(.secondary)
            if payload.items.contains(where: { $0.name.contains("memory.dump") }) {
                Text("crash.privacyDump")
                    .font(.caption)
                    .foregroundStyle(.orange)
            }
            List(payload.items) { item in
                VStack(alignment: .leading, spacing: 4) {
                    HStack {
                        Text(item.included ? "crash.include" : "crash.omit")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(item.included ? .green : .secondary)
                        Text(item.kind)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        Text(item.name)
                            .font(.body.monospaced())
                        if let bytes = item.bytes {
                            Spacer()
                            Text("\(bytes) bytes")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }
                    if let reason = item.reason {
                        Text(reason).font(.caption).foregroundStyle(.orange)
                    }
                    if let preview = item.redactedPreview, !preview.isEmpty {
                        Text(preview)
                            .font(.caption.monospaced())
                            .lineLimit(4)
                    }
                }
                .padding(.vertical, 2)
            }
            if !optedIn {
                Text("crash.off")
                    .foregroundStyle(.orange)
            }
            if let error {
                Text(error).foregroundStyle(.red)
            }
            HStack {
                Button("crash.dontSend", action: onCancel)
                    .ternvaleA11y(label: "crash.dontSend")
                Spacer()
                Button("crash.send") {
                    sending = true
                    onSend()
                }
                .buttonStyle(.borderedProminent)
                .disabled(!optedIn || sending || payload.includedItems.isEmpty)
                .ternvaleA11y(label: "crash.send", hint: "crash.body")
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding()
        .frame(minWidth: 600, minHeight: 400)
    }
}
