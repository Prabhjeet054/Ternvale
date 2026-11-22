import SwiftUI

/// Per-VM passthrough: mic, camera, USB, shares, clipboard. Mic/camera default off.
struct PrivacySettingsView: View {
    let configURL: URL
    var live: PrivacyLiveState?
    let onSave: () -> Void

    @State private var microphone = false
    @State private var camera = false
    @State private var usbEnabled = true
    @State private var clipboard = false
    @State private var clipboardRich = false
    @State private var clipboardDnd = false
    @State private var launchers = false
    @State private var openInGuest = false
    @State private var openOnHost = false
    @State private var shares: [(tag: String, hostPath: String, readOnly: Bool)] = []
    @State private var error: String?
    @State private var loaded = false

    var body: some View {
        Form {
            Section("privacy.mic") {
                Toggle("privacy.mic.toggle", isOn: $microphone)
                    .ternvaleA11y(label: "privacy.mic.toggle", hint: "privacy.mic.help")
                Text("privacy.mic.help")
                .font(.caption)
                .foregroundStyle(.secondary)
                if let live {
                    Text("Live: \(live.microphone)\(reasonSuffix(live.microphoneReason))")
                        .font(.caption)
                }
            }
            Section("privacy.camera") {
                Toggle("privacy.camera.toggle", isOn: $camera)
                    .ternvaleA11y(label: "privacy.camera.toggle", hint: "privacy.camera.help")
                Text("privacy.camera.help")
                .font(.caption)
                .foregroundStyle(.secondary)
                if let live {
                    Text(
                        "Live: \(live.camera) (\(live.cameraTransport))\(reasonSuffix(live.cameraReason))"
                    )
                    .font(.caption)
                }
            }
            Section("privacy.usb") {
                LabeledContent("privacy.usb.xhci") {
                    Text(usbEnabled ? "privacy.on" : "privacy.off")
                }
                Text("privacy.usb.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Section("privacy.shares") {
                if shares.isEmpty {
                    Text("privacy.none").foregroundStyle(.secondary)
                } else {
                    ForEach(Array(shares.enumerated()), id: \.offset) { _, share in
                        VStack(alignment: .leading) {
                            Text(share.tag.isEmpty ? "(no tag)" : share.tag)
                            Text(share.hostPath)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                            if share.readOnly {
                                Text("privacy.readOnly").font(.caption2)
                            }
                        }
                    }
                }
            }
            Section("privacy.clipboard") {
                LabeledContent("privacy.clipboard.agent") {
                    Text(clipboard ? "privacy.on" : "privacy.off")
                }
                Toggle("privacy.clipboard.rich", isOn: $clipboardRich)
                    .ternvaleA11y(label: "privacy.clipboard.rich")
                Toggle("privacy.clipboard.dnd", isOn: $clipboardDnd)
                    .ternvaleA11y(label: "privacy.clipboard.dnd")
                Text("privacy.clipboard.help")
                .font(.caption)
                .foregroundStyle(.secondary)
            }
            Section("privacy.apps") {
                Toggle("privacy.launchers", isOn: $launchers)
                    .ternvaleA11y(label: "privacy.launchers")
                Toggle("privacy.openInGuest", isOn: $openInGuest)
                    .ternvaleA11y(label: "privacy.openInGuest")
                Toggle("privacy.openOnHost", isOn: $openOnHost)
                    .ternvaleA11y(label: "privacy.openOnHost")
                Text("privacy.apps.help")
                .font(.caption)
                .foregroundStyle(.secondary)
            }
            if let error {
                Text(error).foregroundStyle(.red).font(.caption)
            }
            Button("privacy.save") { save() }
                .ternvaleA11y(label: "privacy.save")
        }
        .formStyle(.grouped)
        .onAppear(perform: load)
    }

    private func reasonSuffix(_ reason: String?) -> String {
        guard let reason, !reason.isEmpty else { return "" }
        return " — \(reason)"
    }

    private func load() {
        guard !loaded else { return }
        loaded = true
        do {
            let text = try String(contentsOf: configURL, encoding: .utf8)
            microphone = VMConfigParser.parseAudioInput(in: text)
            camera = VMConfigParser.parseCameraEnabled(in: text)
            usbEnabled = VMConfigParser.parseUsbEnabled(in: text)
            clipboard = VMConfigParser.parseClipboardAgent(in: text)
            clipboardRich = VMConfigParser.parseClipboardRich(in: text)
            clipboardDnd = VMConfigParser.parseClipboardDnd(in: text)
            launchers = VMConfigParser.parseAgentLaunchers(in: text)
            openInGuest = VMConfigParser.parseAgentOpenInGuest(in: text)
            openOnHost = VMConfigParser.parseAgentOpenOnHost(in: text)
            shares = VMConfigParser.parseShares(in: text)
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func save() {
        do {
            var text = try String(contentsOf: configURL, encoding: .utf8)
            text = VMConfigParser.replacingAudioInput(in: text, enabled: microphone)
            text = VMConfigParser.replacingCameraEnabled(in: text, enabled: camera)
            text = VMConfigParser.replacingClipboardRich(in: text, enabled: clipboardRich)
            text = VMConfigParser.replacingClipboardDnd(in: text, enabled: clipboardDnd)
            text = VMConfigParser.replacingAgentLaunchers(in: text, enabled: launchers)
            text = VMConfigParser.replacingAgentOpenInGuest(in: text, enabled: openInGuest)
            text = VMConfigParser.replacingAgentOpenOnHost(in: text, enabled: openOnHost)
            try text.write(to: configURL, atomically: true, encoding: .utf8)
            onSave()
        } catch {
            self.error = error.localizedDescription
        }
    }
}

struct PrivacyLiveState: Equatable {
    var microphone: String
    var microphoneReason: String?
    var camera: String
    var cameraReason: String?
    var cameraTransport: String
}
