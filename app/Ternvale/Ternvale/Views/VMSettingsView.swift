import SwiftUI

/// Per-VM NIC settings written back to `config.toml`.
struct VMSettingsView: View {
    let configURL: URL
    let initial: [NicConfig]
    let onSave: ([NicConfig]) -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var nics: [NicConfig]
    @State private var bridges: [String] = []
    @State private var error: String?

    init(configURL: URL, initial: [NicConfig], onSave: @escaping ([NicConfig]) -> Void) {
        self.configURL = configURL
        self.initial = initial
        self.onSave = onSave
        _nics = State(initialValue: initial.isEmpty ? [NicConfig.user(id: 0)] : initial)
    }

    var body: some View {
        TabView {
            Form {
            ForEach($nics) { $nic in
                Section("settings.nic \(nic.id)") {
                    Picker("settings.backend", selection: $nic.backend) {
                        Text("settings.userNat").tag("user")
                        Text("settings.loopback").tag("loopback")
                        Text("settings.vmnet").tag("vmnet")
                    }
                    .ternvaleA11y(label: "settings.backend")
                    if nic.backend == "vmnet" {
                        Picker("settings.mode", selection: $nic.mode) {
                            Text("settings.shared").tag("shared")
                            Text("settings.hostOnly").tag("host-only")
                            Text("settings.bridged").tag("bridged")
                        }
                        .ternvaleA11y(label: "settings.mode")
                        if nic.mode == "host-only" {
                            TextField("settings.networkName", text: $nic.network)
                                .ternvaleA11y(label: "settings.networkName")
                            Text("settings.hostOnly.help")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        if nic.mode == "bridged" {
                            if bridges.isEmpty {
                                TextField("settings.bridge", text: $nic.bridgeInterface)
                                    .ternvaleA11y(label: "settings.bridge")
                            } else {
                                Picker("settings.bridge", selection: $nic.bridgeInterface) {
                                    ForEach(bridges, id: \.self) { name in
                                        Text(name).tag(name)
                                    }
                                }
                            }
                            Text(VmnetHelperService.bridgedEntitlementMissing)
                                .font(.caption)
                                .foregroundStyle(.orange)
                        }
                    }
                }
            }
            Button("settings.addNic") {
                nics.append(NicConfig.user(id: nics.count))
            }
            .ternvaleA11y(label: "settings.addNic")
            Section("settings.x86") {
                X86SettingsSection(configURL: configURL)
            }
            if let error {
                Text(error).foregroundStyle(.red).font(.caption)
            }
        }
        .formStyle(.grouped)
        .tabItem { Text("settings.network") }

            PrivacySettingsView(configURL: configURL) {
                onSave(nics)
            }
            .tabItem { Text("settings.privacy") }
        }
        .frame(minWidth: 560, minHeight: 460)
        .navigationTitle("settings.title")
        .toolbar {
            ToolbarItem(placement: .cancellationAction) {
                Button("create.cancel") { dismiss() }
                    .ternvaleA11y(label: "create.cancel")
            }
            ToolbarItem(placement: .confirmationAction) {
                Button("settings.save") { save() }
                    .ternvaleA11y(label: "settings.save")
            }
        }
        .onAppear {
            bridges = VmnetHelperService.listBridgeableInterfaces(helperURL: nil)
            if let first = bridges.first {
                for i in nics.indices where nics[i].mode == "bridged" && nics[i].bridgeInterface.isEmpty {
                    nics[i].bridgeInterface = first
                }
            }
        }
    }

    private func save() {
        do {
            let text = try String(contentsOf: configURL, encoding: .utf8)
            let next = VMConfigParser.replacingNics(in: text, nics: nics)
            try next.write(to: configURL, atomically: true, encoding: .utf8)
            onSave(nics)
            dismiss()
        } catch {
            self.error = error.localizedDescription
        }
    }
}
