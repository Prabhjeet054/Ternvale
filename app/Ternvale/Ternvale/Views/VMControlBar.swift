import SwiftUI

struct VMControlBar: View {
    @AppStorage(AppSettings.seamlessWindowsKey) private var seamlessWindows = false
    let vm: VMConfig?
    let state: String
    let phase: VMRuntimePhase
    let crashSummary: String?
    let isRunning: Bool
    let isBusy: Bool
    let statusMessage: String?
    let toolsOutdatedMessage: String?
    let onStart: () -> Void
    let onStop: () -> Void
    let onPause: () -> Void
    let onResume: () -> Void
    let onSeamlessDisabled: () -> Void
    let onSendFeedback: () -> Void
    let onSettings: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 12) {
                if let vm {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(vm.name)
                            .font(.title2)
                        Text(state)
                            .font(.subheadline)
                            .foregroundStyle(colorForPhase)
                    }
                } else {
                    Text("vm.select")
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Button("vm.start", action: onStart)
                    .disabled(vm == nil || isBusy || isRunning)
                    .ternvaleA11y(label: "vm.start", hint: "vm.start.hint")
                    .keyboardShortcut("r", modifiers: [.command])
                Button("vm.stop", action: onStop)
                    .disabled(vm == nil || isBusy || !isRunning)
                    .ternvaleA11y(label: "vm.stop", hint: "vm.stop.hint")
                    .keyboardShortcut(".", modifiers: [.command])
                Button("vm.pause", action: onPause)
                    .disabled(vm == nil || isBusy || phase != .running)
                    .ternvaleA11y(label: "vm.pause", hint: "vm.pause.hint")
                Button("vm.resume", action: onResume)
                    .disabled(vm == nil || isBusy || phase != .paused)
                    .ternvaleA11y(label: "vm.resume", hint: "vm.resume.hint")
                Button("vm.settings", action: onSettings)
                    .disabled(vm == nil || isBusy || isRunning)
                    .ternvaleA11y(label: "vm.settings", hint: "vm.settings.hint")
                    .help("vm.settings.help")
                Button("app.sendFeedback", action: onSendFeedback)
                    .disabled(vm == nil || isBusy)
                    .ternvaleA11y(label: "app.sendFeedback")
                    .help("app.sendFeedback.help")
                Toggle("vm.seamless", isOn: $seamlessWindows)
                    .toggleStyle(.switch)
                    .disabled(isBusy)
                    .ternvaleA11y(label: "vm.seamless")
                    .help("vm.seamless.help")
                    .onChange(of: seamlessWindows) { _, enabled in
                        if !enabled {
                            onSeamlessDisabled()
                        }
                    }
            }
            if phase == .crashed, let crashSummary {
                GroupBox("vm.crashSummary") {
                    Text(crashSummary)
                        .font(.caption)
                        .foregroundStyle(.primary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            if let toolsOutdatedMessage, !toolsOutdatedMessage.isEmpty {
                Text(toolsOutdatedMessage)
                    .font(.caption)
                    .foregroundStyle(.primary)
                    .padding(8)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(.yellow.opacity(0.35))
            }
            if let statusMessage, !statusMessage.isEmpty {
                Text(statusMessage)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .padding()
    }

    private var colorForPhase: Color {
        switch phase {
        case .running: .green
        case .paused: .orange
        case .starting, .stopping: .secondary
        case .crashed: .red
        case .stopped: .secondary
        }
    }
}
