import AppKit
import SwiftUI

final class TernvaleAppDelegate: NSObject, NSApplicationDelegate {
    func applicationWillTerminate(_ notification: Notification) {
        CrashHeartbeat.endClean()
    }
}

@main
struct TernvaleApp: App {
    @NSApplicationDelegateAdaptor(TernvaleAppDelegate.self) private var appDelegate

    init() {
        VmnetHelperService.registerIfNeeded()
        CrashHeartbeat.bootstrap()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                .frame(minWidth: 800, minHeight: 520)
                .ternvaleChrome()
        }
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandGroup(after: .appInfo) {
                Button("app.checkUpdates") {
                    NotificationCenter.default.post(name: .ternvaleCheckUpdates, object: nil)
                }
            }
            CommandGroup(after: .help) {
                Button("app.help") {
                    NotificationCenter.default.post(name: .ternvaleShowHelp, object: nil)
                }
                .keyboardShortcut("?", modifiers: [.command])
                Button("app.releaseNotes") {
                    NotificationCenter.default.post(name: .ternvaleShowHelp, object: nil)
                }
                Button("app.sendFeedback") {
                    NotificationCenter.default.post(name: .ternvaleSendFeedback, object: nil)
                }
                Button("app.preferences") {
                    NotificationCenter.default.post(name: .ternvaleShowPreferences, object: nil)
                }
                Button("app.uninstall") {
                    NotificationCenter.default.post(name: .ternvaleShowUninstall, object: nil)
                }
            }
        }
        Settings {
            PreferencesView()
        }
    }
}

extension Notification.Name {
    static let ternvaleCheckUpdates = Notification.Name("ternvaleCheckUpdates")
    static let ternvaleSendFeedback = Notification.Name("ternvaleSendFeedback")
    static let ternvaleShowPreferences = Notification.Name("ternvaleShowPreferences")
    static let ternvaleShowHelp = Notification.Name("ternvaleShowHelp")
    static let ternvaleShowUninstall = Notification.Name("ternvaleShowUninstall")
}
