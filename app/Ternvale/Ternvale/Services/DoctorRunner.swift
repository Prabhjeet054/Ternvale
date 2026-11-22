import Foundation
import os

/// Runs bundled `ternvale --json doctor` for first-run onboarding.
enum DoctorRunner {
    private static let log = Logger(subsystem: "com.ternvale.app", category: "app")

    struct Check: Decodable, Identifiable {
        var name: String
        var outcome: String
        var detail: String
        var fix: String?
        var id: String { name }
    }

    static func run(helper: URL) throws -> [Check] {
        let process = Process()
        process.executableURL = helper
        process.arguments = ["--json", "doctor"]
        let out = Pipe()
        let err = Pipe()
        process.standardOutput = out
        process.standardError = err
        log.info("running doctor via \(helper.path, privacy: .public)")
        try process.run()
        process.waitUntilExit()
        let data = out.fileHandleForReading.readDataToEndOfFile()
        if process.terminationStatus != 0, data.isEmpty {
            let stderr = String(data: err.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8) ?? ""
            throw DoctorError.failed(stderr)
        }
        return try JSONDecoder().decode([Check].self, from: data)
    }

    enum DoctorError: LocalizedError {
        case failed(String)
        var errorDescription: String? {
            switch self {
            case .failed(let s): s.isEmpty ? "ternvale doctor failed" : s
            }
        }
    }
}
