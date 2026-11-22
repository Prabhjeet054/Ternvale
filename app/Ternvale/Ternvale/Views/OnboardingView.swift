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
            Group {
                switch step {
                case 0:
                    Text("onboard.welcome")
                        .font(.title)
                    Text("onboard.welcome.body")
                        .foregroundStyle(.secondary)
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
                    .ternvaleA11y(label: "onboard.next")
                    .keyboardShortcut(.defaultAction)
                } else {
                    Button("create.create") {
                        onCreateFirstVM()
                        finish()
                    }
                    .ternvaleA11y(label: "create.create", hint: "vm.new.hint")
                    .keyboardShortcut(.defaultAction)
                }
            }
        }
        .padding(24)
        .frame(minWidth: 600, minHeight: 480)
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
