import XCTest
@testable import Ternvale

final class LocalizationTests: XCTestCase {
    func testCatalogListsEnglishFrenchAndPseudo() throws {
        let data = try Data(contentsOf: catalogURL())
        let json = try XCTUnwrap(String(data: data, encoding: .utf8))
        XCTAssertTrue(json.contains("\"fr\""))
        XCTAssertTrue(json.contains("\"en-XA\""))
        XCTAssertTrue(json.contains("vm.start"))
    }

    func testOnboardingFlagDefaultsOff() {
        UserDefaults.standard.removeObject(forKey: AppSettings.onboardingCompleteKey)
        XCTAssertFalse(AppSettings.onboardingComplete)
    }

    func testPseudoLocaleWrapsEnglish() throws {
        let url = catalogURL()
        let data = try Data(contentsOf: url)
        let json = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
        let strings = try XCTUnwrap(json["strings"] as? [String: Any])
        XCTAssertGreaterThan(strings.count, 20)
        for (key, raw) in strings {
            let entry = try XCTUnwrap(raw as? [String: Any], key)
            let locs = try XCTUnwrap(entry["localizations"] as? [String: Any], key)
            for lang in ["en", "fr", "en-XA"] {
                XCTAssertNotNil(locs[lang], "\(key) missing \(lang)")
            }
            let xa = stringUnit(locs["en-XA"])
            XCTAssertTrue(xa.hasPrefix("[!!! "), "\(key) \(xa)")
            XCTAssertTrue(xa.hasSuffix(" !!!]"), "\(key) \(xa)")
        }
    }

    private func catalogURL() -> URL {
        let tests = URL(fileURLWithPath: #filePath)
        return tests
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Ternvale/Localizable.xcstrings")
    }

    private func stringUnit(_ raw: Any?) -> String {
        let loc = raw as? [String: Any]
        let unit = loc?["stringUnit"] as? [String: Any]
        return unit?["value"] as? String ?? ""
    }
}
