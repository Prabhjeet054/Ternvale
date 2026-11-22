import SwiftUI

struct UninstallView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var deleteVms = false
    @State private var output = ""
    @State private var busy = false

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("uninstall.title").font(.title)
            Text("uninstall.body")
            Toggle("uninstall.deleteVms", isOn: $deleteVms)
                .ternvaleA11y(label: "uninstall.deleteVms")
            if !output.isEmpty {
                ScrollView {
                    Text(output)
                        .font(.system(.caption, design: .monospaced))
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(maxHeight: 160)
            }
            HStack {
                Button("create.cancel") { dismiss() }
                    .ternvaleA11y(label: "create.cancel")
                    .keyboardShortcut(.cancelAction)
                Spacer()
                Button("uninstall.run", role: .destructive) {
                    runUninstall()
                }
                .disabled(busy)
                .ternvaleA11y(label: "uninstall.run", hint: "uninstall.body")
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(24)
        .frame(minWidth: 560, minHeight: 400)
        .ternvaleChrome()
    }

    private func runUninstall() {
        busy = true
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let helper = try VMProcessManager.helperBinaryURL()
                let process = Process()
                process.executableURL = helper
                var args = ["uninstall", "--yes"]
                if deleteVms {
                    args.append("--delete-vms")
                }
                process.arguments = args
                let pipe = Pipe()
                process.standardOutput = pipe
                process.standardError = pipe
                try process.run()
                process.waitUntilExit()
                let data = pipe.fileHandleForReading.readDataToEndOfFile()
                let text = String(data: data, encoding: .utf8) ?? ""
                DispatchQueue.main.async {
                    output = text
                    busy = false
                }
            } catch {
                DispatchQueue.main.async {
                    output = error.localizedDescription
                    busy = false
                }
            }
        }
    }
}
