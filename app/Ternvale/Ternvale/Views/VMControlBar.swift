import SwiftUI

struct VMControlBar: View {
    @AppStorage(AppSettings.seamlessWindowsKey) private var seamlessWindows = false
    let vm: VMConfig?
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
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .center, spacing: 14) {
                identity
                Spacer(minLength: 8)
                ViewThatFits(in: .horizontal) {
                    controls(iconOnly: false)
                    controls(iconOnly: true)
                }
            }
            if phase == .crashed, let crashSummary {
                StatusBanner(kind: .error, text: crashSummary)
                    .accessibilityLabel(Text("vm.crashSummary"))
            }
            if let toolsOutdatedMessage, !toolsOutdatedMessage.isEmpty {
                StatusBanner(kind: .warning, text: toolsOutdatedMessage)
            }
            if let statusMessage, !statusMessage.isEmpty {
                StatusBanner(kind: phase == .crashed ? .error : .info, text: statusMessage)
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .background(.bar)
    }

    @ViewBuilder
    private var identity: some View {
        if let vm {
            HStack(spacing: 12) {
                GuestGlyph(profile: vm.profile, size: 36)
                VStack(alignment: .leading, spacing: 3) {
                    Text(vm.name)
                        .font(.title3.weight(.semibold))
                    HStack(spacing: 8) {
                        PhaseBadge(phase: phase)
                        Text(vm.cpuRamLabel)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }
        } else {
            Text("vm.select")
                .foregroundStyle(.secondary)
        }
    }

    private func controls(iconOnly: Bool) -> some View {
        HStack(spacing: 8) {
            Button(action: onStart) {
                labeled("vm.start", systemImage: "play.fill", iconOnly: iconOnly)
            }
            .buttonStyle(.borderedProminent)
            .disabled(vm == nil || isBusy || isRunning)
            .ternvaleA11y(label: "vm.start", hint: "vm.start.hint")
            .keyboardShortcut("r", modifiers: [.command])

            Button(action: onStop) {
                labeled("vm.stop", systemImage: "stop.fill", iconOnly: iconOnly)
            }
            .buttonStyle(.bordered)
            .disabled(vm == nil || isBusy || !isRunning)
            .ternvaleA11y(label: "vm.stop", hint: "vm.stop.hint")
            .keyboardShortcut(".", modifiers: [.command])

            Button(action: onPause) {
                labeled("vm.pause", systemImage: "pause.fill", iconOnly: iconOnly)
            }
            .buttonStyle(.bordered)
            .disabled(vm == nil || isBusy || phase != .running)
            .ternvaleA11y(label: "vm.pause", hint: "vm.pause.hint")

            Button(action: onResume) {
                labeled("vm.resume", systemImage: "playpause.fill", iconOnly: iconOnly)
            }
            .buttonStyle(.bordered)
            .disabled(vm == nil || isBusy || phase != .paused)
            .ternvaleA11y(label: "vm.resume", hint: "vm.resume.hint")

            Button(action: onSettings) {
                labeled("vm.settings", systemImage: "gearshape", iconOnly: iconOnly)
            }
            .buttonStyle(.bordered)
            .disabled(vm == nil || isBusy || isRunning)
            .ternvaleA11y(label: "vm.settings", hint: "vm.settings.hint")
            .help("vm.settings.help")

            Button(action: onSendFeedback) {
                labeled("app.sendFeedback", systemImage: "envelope", iconOnly: iconOnly)
            }
            .buttonStyle(.bordered)
            .disabled(vm == nil || isBusy)
            .ternvaleA11y(label: "app.sendFeedback")
            .help("app.sendFeedback.help")

            Toggle("vm.seamless", isOn: $seamlessWindows)
                .toggleStyle(.switch)
                .disabled(isBusy)
                .ternvaleA11y(label: "vm.seamless")
                .help("vm.seamless.help")
                .modifier(OptionalHiddenLabels(hidden: iconOnly))
                .onChange(of: seamlessWindows) { _, enabled in
                    if !enabled {
                        onSeamlessDisabled()
                    }
                }
        }
        .controlSize(.regular)
    }

    @ViewBuilder
    private func labeled(_ title: LocalizedStringKey, systemImage: String, iconOnly: Bool) -> some View {
        if iconOnly {
            Label(title, systemImage: systemImage).labelStyle(.iconOnly)
        } else {
            Label(title, systemImage: systemImage).labelStyle(.titleAndIcon)
        }
    }
}

private struct OptionalHiddenLabels: ViewModifier {
    let hidden: Bool
    func body(content: Content) -> some View {
        if hidden {
            content.labelsHidden()
        } else {
            content
        }
    }
}
