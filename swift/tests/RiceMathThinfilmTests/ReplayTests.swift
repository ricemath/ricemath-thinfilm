import Foundation
import RiceMathThinfilm
import XCTest

final class ReplayTests: XCTestCase {
    struct Row {
        let name: String
        let component: Int
        let polarization: Polarization
        let values: [Double]
        let spread: [Double]
        let std: Double
        let correlated: Bool
    }

    static func rows() throws -> [Row] {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY_DATA"] else {
            throw MissingInput("the variable RICEMATH_REPLAY_DATA is not set")
        }
        var rows: [Row] = []
        for line in try readText(URL(fileURLWithPath: path)).split(separator: "\n") {
            if line.hasPrefix("#") || line.allSatisfy(\.isWhitespace) { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            rows.append(Row(
                name: f[0], component: Int(f[1])!, polarization: f[2] == "P" ? .p : .s,
                values: numbers(f[3]), spread: numbers(f[4]), std: Double(f[7])!,
                correlated: Double(f[5])! != 0))
        }
        return rows
    }

    struct MissingInput: Error, CustomStringConvertible {
        let description: String
        init(_ text: String) { description = text }
    }

    func replay(_ table: [String: ReplayCall], tolerance: Double) throws -> Int {
        let rows = try Self.rows()
        var replayed = 0
        var skipped = 0
        var seen = Set<String>()
        for row in rows {
            if row.correlated {
                skipped += 1
                continue
            }
            guard let call = table[row.name] else {
                XCTFail("no Swift call for the reference function \(row.name)")
                continue
            }
            let result = try call(row.polarization, row.values, row.spread)
            let what = "\(row.name) \(row.component)"
            XCTAssertTrue(result.used, "\(what): not every value was used")
            let value = result.measured[row.component].value
            let plain = result.plain[row.component]
            XCTAssertTrue(
                value.bitPattern == plain.bitPattern || (value.isNaN && plain.isNaN),
                "\(what) value \(value) differs from the plain call \(plain)")
            XCTAssertTrue(
                close(result.measured[row.component].std, row.std, tolerance),
                "\(what) std dev \(result.measured[row.component].std) expected \(row.std)")
            seen.insert(row.name)
            replayed += 1
        }
        let without = table.keys.filter { !seen.contains($0) }.sorted()
        print("replay: \(replayed) rows, \(skipped) correlated rows left out (the Swift calls take"
            + " independent inputs); no reference data for: \(without)")
        XCTAssertEqual(replayed + skipped, rows.count)
        return replayed
    }

    func testReplayDouble() throws {
        let count = try replay(replayTable(), tolerance: 1e-9)
        XCTAssertGreaterThanOrEqual(count, 70)
    }

    func testReplayFloat() throws {
        let count = try replay(replayTableF32(), tolerance: 2e-3)
        XCTAssertGreaterThanOrEqual(count, 70)
    }
}
