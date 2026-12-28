import Foundation
import XCTest
import RiceMathMaterialsOptical

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let root = repoRoot()
        let headers = [
            root + "/capi/include/ricemath_materialsoptical.h",
            root + "/capi/include/ricemath_materials_optical_uncertain.h",
        ]
        let pattern = try NSRegularExpression(
            pattern: "^(?:int32_t|const char \\*)\\s*(rm_[A-Za-z0-9_]+)\\(",
            options: [.anchorsMatchLines])
        var names: [String] = []
        for path in headers {
            let text = try String(contentsOfFile: path, encoding: .utf8)
            let range = NSRange(location: 0, length: (text as NSString).length)
            for match in pattern.matches(in: text, range: range) {
                names.append((text as NSString).substring(with: match.range(at: 1)))
            }
        }
        XCTAssertFalse(names.isEmpty, "the C headers have no function")
        let folder = root + "/swift/Sources/RiceMathMaterialsOptical"
        var sources = ""
        let files = try FileManager.default.contentsOfDirectory(atPath: folder)
        for name in files where name.hasSuffix(".swift") {
            sources += try String(contentsOfFile: folder + "/" + name, encoding: .utf8)
        }
        var reasons: [String: String] = [:]
        let tsv = root + "/swift/not-in-this-package.tsv"
        if FileManager.default.fileExists(atPath: tsv) {
            let text = try String(contentsOfFile: tsv, encoding: .utf8)
            for line in text.split(separator: "\n") where !line.hasPrefix("#") {
                let parts = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
                if parts.count == 2 {
                    reasons[String(parts[0])] = String(parts[1])
                }
            }
        }
        var missing: [String] = []
        for name in names where !sources.contains(name + "(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(
            missing.isEmpty,
            "no Swift call and no reason: " + missing.joined(separator: ", "))
    }
}
