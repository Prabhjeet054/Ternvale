import SwiftUI

/// App-wide update channel, install consent, and crash-report opt-in.
struct PreferencesView: View {
    @AppStorage(AppSettings.updateChannelKey) private var channel = "stable"
    @AppStorage(AppSettings.autoInstallUpdatesKey) private var autoInstall = false
    @AppStorage(AppSettings.crashReportingOptInKey) private var crashOptIn = false
    var onCheckUpdates: () -> Void = {
        NotificationCenter.default.post(name: .ternvaleCheckUpdates, object: nil)
    }
    var onConsentChanged: () -> Void = {}

    var body: some View {
        Form {
            Section("prefs.updates") {
                Picker("prefs.channel", selection: $channel) {
                    Text("prefs.stable").tag("stable")
                    Text("prefs.beta").tag("beta")
                }
                .ternvaleA11y(label: "prefs.channel")
                Toggle("prefs.autoInstall", isOn: $autoInstall)
                    .ternvaleA11y(label: "prefs.autoInstall", hint: "prefs.autoInstall.help")
                Text("prefs.autoInstall.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Button("app.checkUpdates", action: onCheckUpdates)
                    .ternvaleA11y(label: "app.checkUpdates")
            }
            Section("prefs.crash") {
                Toggle("prefs.crash.toggle", isOn: $crashOptIn)
                    .ternvaleA11y(label: "prefs.crash.toggle", hint: "prefs.crash.help")
                Text("prefs.crash.help")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Section("prefs.privacy") {
                Text("prefs.privacy.help")
                    .font(.caption)
            }
        }
        .formStyle(.grouped)
        .padding()
        .frame(minWidth: 480, minHeight: 360)
        .onChange(of: autoInstall) { _, _ in
            SparkleUpdater.syncDefaults()
            onConsentChanged()
        }
        .onChange(of: channel) { _, _ in
            SparkleUpdater.syncDefaults()
            onConsentChanged()
        }
    }
}
