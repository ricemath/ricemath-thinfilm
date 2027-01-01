import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Every C name of the headers, read when the test runs.
    static func headerNames() throws -> [String] {
        let root = repositoryRoot()
        var names = Set<String>()
        let expression = try NSRegularExpression(pattern: "rm_thinfilm_(\\w+)\\(")
        for file in ["ricemath_thinfilm.h", "ricemath_thinfilm_uncertain.h"] {
            let text = try readText(root.appendingPathComponent("capi/include/" + file))
            let range = NSRange(text.startIndex..., in: text)
            for match in expression.matches(in: text, range: range) {
                names.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        return names.sorted()
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let root = repositoryRoot()
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no function found in the C headers")
        let folder = root.appendingPathComponent("swift/Sources/RiceMathThinfilm")
        var source = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: folder.path)
        where file.hasSuffix(".swift") {
            source += try readText(folder.appendingPathComponent(file))
        }
        let table = try readText(root.appendingPathComponent("swift/not-in-this-package.tsv"))
        var reasons: [String: String] = [:]
        for line in table.split(separator: "\n") {
            let columns = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(columns.count, 2, "a line of not-in-this-package.tsv needs a reason")
            if columns.count == 2 { reasons[String(columns[0])] = String(columns[1]) }
        }
        var missing: [String] = []
        for name in names where !source.contains("rm_thinfilm_\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing)")
        for name in reasons.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names a function that the headers lack: \(name)")
        }
        print("coverage: \(names.count - reasons.count) functions with a call, \(reasons.count) with a reason")
    }

    func testEveryPlainFunctionHasAFloatForm() throws {
        let names = Set(try Self.headerNames())
        for name in names where !name.hasSuffix("_f32") && !name.hasSuffix("_f32_u")
            && !name.contains("_propagate") && !name.hasSuffix("_u")
            && !["error_kind", "error_kind_name", "version", "uncertain_note_text"].contains(name) {
            // The forms of this language come with its own task.
            let base = name.hasSuffix("_ratio") ? String(name.dropLast(6))
                : name.hasSuffix("_i64") ? String(name.dropLast(4)) : name
            if base != name && names.contains(base) { continue }
            XCTAssertTrue(names.contains(name + "_f32"), "no float form of \(name)")
        }
    }
}
