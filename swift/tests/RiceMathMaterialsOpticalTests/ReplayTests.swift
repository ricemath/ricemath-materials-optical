import Foundation
import XCTest
import RiceMathMaterialsOptical

final class ReplayTests: XCTestCase {
    func testJavaReplayAgreesAtTheJavaTolerance() throws {
        let root = repoRoot()
        let path = root + "/tests/data/uncertain_reference.tsv"
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var compared: Set<String> = []
        var rows = 0
        for raw in text.split(separator: "\n", omittingEmptySubsequences: false) {
            let line = String(raw)
            if line.isEmpty || line.hasPrefix("#") || line.hasPrefix("function\t") {
                continue
            }
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            XCTAssertGreaterThanOrEqual(fields.count, 9, line)
            let function = fields[0]
            if function.hasSuffix("_propagate") {
                continue
            }
            guard function.hasSuffix("_u") else { continue }
            let values = fields[2].split(separator: ",").map { Double($0)! }
            let devs = fields[3].split(separator: ",").map { Double($0)! }
            let component = Int(fields[4]) ?? -1
            guard let result = try RiceMathMaterialsOptical.replayRow(
                function, Int(fields[1]) ?? -1, values, devs
            ) else {
                XCTFail("no Swift replay for \(function)")
                continue
            }
            XCTAssertGreaterThan(result.outputs.count, component, function)
            let out = result.outputs[component]
            XCTAssertTrue(out.available, function + " available")
            let tolerance = Double(fields[8]) ?? 1
            assertClose(Double(fields[5])!, out.value, tolerance, function + " value")
            assertClose(Double(fields[7])!, out.stdDev, tolerance, function + " stdDev")
            let gradient = fields[6].split(separator: ",").map { Double($0)! }
            XCTAssertEqual(out.gradient.count, gradient.count, function + " gradient length")
            for index in 0..<gradient.count {
                assertClose(gradient[index], out.gradient[index], tolerance, function + " gradient")
            }
            compared.insert("rm_materials_optical_" + function)
            compared.insert("rm_materialsoptical_" + function)
            rows += 1
        }
        XCTAssertGreaterThanOrEqual(rows, 10, "rows replayed")
        try nameFunctionsWithoutReplay(root: root, compared: compared)
        print("ReplayTest passed \(rows)")
    }

    private func assertClose(_ expected: Double, _ actual: Double, _ tolerance: Double, _ name: String) {
        let limit = max(1e-13, tolerance * abs(expected))
        XCTAssertLessThanOrEqual(abs(expected - actual), limit, "\(name): expected \(expected) got \(actual)")
    }

    private func nameFunctionsWithoutReplay(root: String, compared: Set<String>) throws {
        let headers = [
            root + "/capi/include/ricemath_materialsoptical.h",
            root + "/capi/include/ricemath_materials_optical_uncertain.h",
        ]
        let pattern = try NSRegularExpression(
            pattern: "^(?:int32_t|const char \\*)\\s*(rm_[A-Za-z0-9_]+)\\(",
            options: [.anchorsMatchLines])
        for path in headers {
            let text = try String(contentsOfFile: path, encoding: .utf8)
            let range = NSRange(location: 0, length: (text as NSString).length)
            for match in pattern.matches(in: text, range: range) {
                let name = (text as NSString).substring(with: match.range(at: 1))
                if compared.contains(name) { continue }
                print("no replay data: \(name): \(replayReason(name))")
            }
        }
    }

    private func replayReason(_ name: String) -> String {
        if name.hasSuffix("_f32_u") || name.hasSuffix("_f32") {
            return "the Java replay table has no float row"
        }
        if name.hasSuffix("_propagate") {
            return "the Java replay compares independent rows, not correlated rows"
        }
        if name.hasSuffix("_u") {
            return "no row in the Java replay table"
        }
        return "the Java replay table has no plain row"
    }
}

func repoRoot() -> String {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 {
        url.deleteLastPathComponent()
    }
    return url.path
}
