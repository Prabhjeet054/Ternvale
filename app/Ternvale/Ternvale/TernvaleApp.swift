import AppKit
import SwiftUI

final class TernvaleAppDelegate: NSObject, NSApplicationDelegate {
    func applicationWillTerminate(_ notification: Notification) {
        CrashHeartbeat.endClean()
    }

    /// Closing the last window is a normal quit (clears `session.alive`).
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        CrashHeartbeat.endClean()
        return .terminateNow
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
                .frame(minWidth: 960, minHeight: 600)
                .ternvaleChrome()
        }
        .defaultSize(width: 1120, height: 740)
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
