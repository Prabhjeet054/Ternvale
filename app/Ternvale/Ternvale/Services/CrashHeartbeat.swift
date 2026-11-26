import Darwin
import Foundation
import os

/// Next-launch offer if the app process did not exit cleanly.
enum CrashHeartbeat {
    private static let log = Logger(subsystem: "com.ternvale.app", category: "crash")
    private static var launchOffer = false

    static var markerURL: URL {
        TernvalePaths.applicationSupport.appendingPathComponent("session.alive")
    }

    static func begin() {
        try? FileManager.default.createDirectory(
            at: TernvalePaths.applicationSupport,
            withIntermediateDirectories: true
        )
        let pid = ProcessInfo.processInfo.processIdentifier
        try? "\(pid)\n".write(to: markerURL, atomically: true, encoding: .utf8)
    }

    static func endClean() {
        try? FileManager.default.removeItem(at: markerURL)
    }

    static func leftoverUncleanExit() -> Bool {
        guard let old = readPid() else { return false }
        let me = ProcessInfo.processInfo.processIdentifier
        if old == me {
            return false
        }
        return !processIsRunning(old)
    }

    /// Call from `TernvaleApp.init`. Safe if SwiftUI constructs `App` twice.
    static func bootstrap() {
        if leftoverUncleanExit() {
            launchOffer = true
            log.info("previous app session ended without a clean shutdown")
        }
        begin()
    }

    static func takeLaunchOffer() -> Bool {
        let value = launchOffer
        launchOffer = false
        guard value else { return false }
        if !AppSettings.crashReportingOptIn {
            log.info("skipping unclean-shutdown preview; crash reporting is off")
            return false
        }
        return true
    }

    private static func readPid() -> pid_t? {
        guard let text = try? String(contentsOf: markerURL, encoding: .utf8) else {
            return nil
        }
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed == "running" {
            return -1
        }
        return pid_t(trimmed)
    }

    private static func processIsRunning(_ pid: pid_t) -> Bool {
        if pid <= 0 { return false }
        return kill(pid, 0) == 0
    }
}
