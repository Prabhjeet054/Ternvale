import SwiftUI

struct VMListView: View {
    let vms: [VMConfig]
    @Binding var selection: VMConfig?
    let phase: VMRuntimePhase
    let onRefresh: () -> Void
    let onCreate: () -> Void

    var body: some View {
        Group {
            if vms.isEmpty {
                emptyLibrary
            } else {
                List(selection: $selection) {
                    Section("vm.list.section") {
                        ForEach(vms) { vm in
                            HStack(spacing: 10) {
                                GuestGlyph(profile: vm.profile, size: 28)
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(vm.name)
                                        .font(.headline)
                                        .lineLimit(1)
                                    Text(vm.cpuRamLabel)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                                Spacer(minLength: 0)
                                if selection?.id == vm.id {
                                    Circle()
                                        .fill(phase.badgeColor)
                                        .frame(width: 8, height: 8)
                                        .accessibilityHidden(true)
                                }
                            }
                            .padding(.vertical, 4)
                            .tag(vm)
                            .accessibilityElement(children: .combine)
                            .accessibilityLabel(Text(vm.name))
                            .accessibilityHint(Text(vm.cpuRamLabel))
                        }
                    }
                }
                .listStyle(.sidebar)
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button(action: onCreate) {
                    Label("vm.new", systemImage: "plus")
                }
                .ternvaleA11y(label: "vm.new", hint: "vm.new.hint")
            }
            ToolbarItem(placement: .automatic) {
                Button(action: onRefresh) {
                    Label("vm.refresh", systemImage: "arrow.clockwise")
                }
                .ternvaleA11y(label: "vm.refresh", hint: "vm.refresh.hint")
            }
        }
        .navigationTitle("Ternvale")
    }

    private var emptyLibrary: some View {
        VStack(spacing: 12) {
            Image(systemName: "rectangle.stack.badge.plus")
                .font(.system(size: 36, weight: .light))
                .foregroundStyle(TernvaleTheme.accent)
                .accessibilityHidden(true)
            Text("vm.list.empty")
                .font(.headline)
                .multilineTextAlignment(.center)
                .foregroundStyle(.secondary)
            Text("vm.list.empty.hint")
                .font(.callout)
                .foregroundStyle(.tertiary)
                .multilineTextAlignment(.center)
            Button(action: onCreate) {
                Label("vm.new", systemImage: "plus")
            }
            .buttonStyle(.borderedProminent)
            .ternvaleA11y(label: "vm.new", hint: "vm.new.hint")
        }
        .padding(20)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
