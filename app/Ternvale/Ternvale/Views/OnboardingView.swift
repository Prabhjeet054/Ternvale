import SwiftUI

/// First-run wizard: welcome, `doctor`, permissions, create a VM.
struct OnboardingView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var step = 0
    @State private var checks: [DoctorRunner.Check] = []
    @State private var doctorError: String?
    @State private var runningDoctor = false
    let onCreateFirstVM: () -> Void
    let onFinished: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(spacing: 8) {
                ForEach(0..<4, id: \.self) { index in
                    Capsule()
                        .fill(index <= step ? TernvaleTheme.accent : Color.secondary.opacity(0.25))
                        .frame(height: 4)
                }
            }
            .accessibilityHidden(true)
            Group {
                switch step {
                case 0:
                    Image(systemName: "desktopcomputer")
                        .font(.system(size: 40, weight: .light))
                        .foregroundStyle(TernvaleTheme.accent)
                        .accessibilityHidden(true)
                    Text("onboard.welcome")
                        .font(.largeTitle.weight(.semibold))
                    Text("onboard.welcome.body")
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                case 1:
                    Text("onboard.doctor")
                        .font(.title2)
                    if runningDoctor {
                        ProgressView()
                            .ternvaleA11y(label: "onboard.doctor", hint: "onboard.doctor.running")
                    } else if let doctorError {
                        Text(doctorError).foregroundStyle(.red)
                    } else {
                        List(checks) { check in
                            VStack(alignment: .leading) {
                                Text("\(check.outcome.uppercased())  \(check.name)")
                                    .font(.headline)
                                Text(check.detail).font(.caption)
                                if let fix = check.fix {
                                    Text(fix).font(.caption2).foregroundStyle(.secondary)
                                }
                            }
                            .accessibilityElement(children: .combine)
                        }
                    }
                case 2:
                    Text("onboard.permissions")
                        .font(.title2)
                    Text("onboard.permissions.body")
                default:
                    Text("create.title")
                        .font(.title2)
                    Text("onboard.create.body")
                        .foregroundStyle(.secondary)
                }
            }
            Spacer()
            HStack {
                Button("onboard.skip") {
                    finish()
                }
                .ternvaleA11y(label: "onboard.skip")
                .keyboardShortcut(.cancelAction)
                Spacer()
                if step < 3 {
                    Button("onboard.next") {
                        advance()
                    }
                    .buttonStyle(.borderedProminent)
                    .ternvaleA11y(label: "onboard.next")
                    .keyboardShortcut(.defaultAction)
                } else {
                    Button("create.create") {
                        onCreateFirstVM()
                        finish()
                    }
                    .buttonStyle(.borderedProminent)
                    .ternvaleA11y(label: "create.create", hint: "vm.new.hint")
                    .keyboardShortcut(.defaultAction)
                }
            }
        }
        .padding(28)
        .frame(minWidth: 620, minHeight: 500)
        .ternvaleChrome()
        .onAppear {
            if step == 1 { runDoctor() }
        }
        .onChange(of: step) { _, new in
            if new == 1 { runDoctor() }
        }
    }

    private func advance() {
        step += 1
    }

    private func finish() {
        onFinished()
        dismiss()
    }

    private func runDoctor() {
        runningDoctor = true
        doctorError = nil
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let helper = try VMProcessManager.helperBinaryURL()
                let result = try DoctorRunner.run(helper: helper)
                DispatchQueue.main.async {
                    checks = result
                    runningDoctor = false
                }
            } catch {
                DispatchQueue.main.async {
                    doctorError = error.localizedDescription
                    runningDoctor = false
                }
            }
        }
    }
}
