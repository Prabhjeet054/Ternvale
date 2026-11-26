import SwiftUI

enum CreateGuestKind: String, CaseIterable, Identifiable {
    case linux
    case windows
    case macos
    var id: String { rawValue }
}

struct NewVMRequest {
    var name: String
    var kernelPath: String?
    var kind: CreateGuestKind
    var windowsIso: String
    var password: String
    var productKey: String
    var ipsw: String
}

struct CreateVMView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var kernelPath = ""
    @State private var kind: CreateGuestKind = .linux
    @State private var windowsIso = ""
    @State private var password = ""
    @State private var productKey = ""
    @State private var ipsw = ""

    let onCreate: (NewVMRequest) -> Void

    var body: some View {
        Form {
            TextField("create.name", text: $name)
                .ternvaleA11y(label: "create.name")
            Picker("create.profile", selection: $kind) {
                Label("create.linux", systemImage: "terminal.fill").tag(CreateGuestKind.linux)
                Label("create.windows", systemImage: "square.grid.2x2.fill").tag(CreateGuestKind.windows)
                Label("create.macos", systemImage: "apple.logo").tag(CreateGuestKind.macos)
            }
            .pickerStyle(.segmented)
            .ternvaleA11y(label: "create.profile")
            if kind == .windows {
                TextField("create.iso", text: $windowsIso)
                    .ternvaleA11y(label: "create.iso")
                SecureField("create.password", text: $password)
                    .ternvaleA11y(label: "create.password")
                TextField("create.productKey", text: $productKey)
                    .ternvaleA11y(label: "create.productKey")
                Text("create.windows.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else if kind == .macos {
                TextField("create.ipsw", text: $ipsw)
                    .ternvaleA11y(label: "create.ipsw", hint: "create.macos.help")
                Text("create.macos.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                TextField("create.kernel", text: $kernelPath)
                    .ternvaleA11y(label: "create.kernel")
                Text("create.linux.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .frame(minWidth: 540, minHeight: kind == .linux ? 340 : 440)
        .toolbar {
            ToolbarItem(placement: .cancellationAction) {
                Button("create.cancel") { dismiss() }
                    .ternvaleA11y(label: "create.cancel")
            }
            ToolbarItem(placement: .confirmationAction) {
                Button("create.create") {
                    onCreate(
                        NewVMRequest(
                            name: name,
                            kernelPath: kernelPath.nilIfEmpty,
                            kind: kind,
                            windowsIso: windowsIso,
                            password: password,
                            productKey: productKey,
                            ipsw: ipsw
                        )
                    )
                    dismiss()
                }
                .disabled(!canCreate)
                .ternvaleA11y(label: "create.create", hint: "vm.new.hint")
            }
        }
        .navigationTitle("create.title")
    }

    private var canCreate: Bool {
        let n = name.trimmingCharacters(in: .whitespaces)
        if n.isEmpty { return false }
        switch kind {
        case .windows:
            return !windowsIso.trimmingCharacters(in: .whitespaces).isEmpty
                && !password.isEmpty
        case .linux, .macos:
            return true
        }
    }
}

private extension String {
    var nilIfEmpty: String? {
        let t = trimmingCharacters(in: .whitespacesAndNewlines)
        return t.isEmpty ? nil : t
    }
}
