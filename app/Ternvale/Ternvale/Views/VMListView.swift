import SwiftUI

struct VMListView: View {
    let vms: [VMConfig]
    @Binding var selection: VMConfig?
    let liveState: String
    let onRefresh: () -> Void
    let onCreate: () -> Void

    var body: some View {
        List(selection: $selection) {
            Section("vm.list.section") {
                if vms.isEmpty {
                    Text("vm.list.empty")
                        .foregroundStyle(.secondary)
                        .font(.callout)
                }
                ForEach(vms) { vm in
                    VStack(alignment: .leading, spacing: 2) {
                        Text(vm.name)
                            .font(.headline)
                        Text("vm.cpuRam \(vm.cpus) \(vm.ramMiB)")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    .tag(vm)
                    .accessibilityElement(children: .combine)
                    .accessibilityLabel(Text(vm.name))
                    .accessibilityHint(Text("vm.cpuRam \(vm.cpus) \(vm.ramMiB)"))
                }
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("vm.new", action: onCreate)
                    .ternvaleA11y(label: "vm.new", hint: "vm.new.hint")
            }
            ToolbarItem(placement: .automatic) {
                Button("vm.refresh", action: onRefresh)
                    .ternvaleA11y(label: "vm.refresh", hint: "vm.refresh.hint")
            }
            if let selection {
                ToolbarItem(placement: .status) {
                    Text(selection.name)
                }
                ToolbarItem(placement: .status) {
                    Text(liveState)
                        .foregroundStyle(.secondary)
                }
            }
        }
        .navigationTitle("Ternvale")
    }
}
