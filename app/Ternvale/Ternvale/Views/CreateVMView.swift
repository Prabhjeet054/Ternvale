import SwiftUI

struct NewVMRequest {
    var name: String
    var kernelPath: String?
    var windowsUnattended: Bool
    var windowsIso: String
    var password: String
    var productKey: String
}

struct CreateVMView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var kernelPath = ""
    @State private var windowsUnattended = false
    @State private var windowsIso = ""
    @State private var password = ""
    @State private var productKey = ""

    let onCreate: (NewVMRequest) -> Void

    var body: some View {
        Form {
            TextField("create.name", text: $name)
                .ternvaleA11y(label: "create.name")
            Toggle("create.windows", isOn: $windowsUnattended)
                .ternvaleA11y(label: "create.windows")
            if windowsUnattended {
                TextField("create.iso", text: $windowsIso)
                    .ternvaleA11y(label: "create.iso")
                SecureField("create.password", text: $password)
                    .ternvaleA11y(label: "create.password")
                TextField("create.productKey", text: $productKey)
                    .ternvaleA11y(label: "create.productKey")
                Text("create.windows.help")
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
        .frame(minWidth: 520, minHeight: windowsUnattended ? 420 : 280)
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
                            windowsUnattended: windowsUnattended,
                            windowsIso: windowsIso,
                            password: password,
                            productKey: productKey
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
        if windowsUnattended {
            return !windowsIso.trimmingCharacters(in: .whitespaces).isEmpty
                && !password.isEmpty
        }
        return true
    }
}

private extension String {
    var nilIfEmpty: String? {
        let t = trimmingCharacters(in: .whitespacesAndNewlines)
        return t.isEmpty ? nil : t
    }
}
