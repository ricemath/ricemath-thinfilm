import Foundation
import XCTest
import RiceMathThinfilm

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let expected = try interfaceReflectance(
            polarization: .s, incident: Complex(re: 1, im: 0),
            transmitted: Complex(re: 1.5, im: 0), tangentialIndex: 0)
        let results = Collector<Double>()
        let failures = Collector<String>()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<2000 {
                do {
                    let r = try interfaceReflectance(
                        polarization: .s, incident: Complex(re: 1, im: 0),
                        transmitted: Complex(re: 1.5, im: 0), tangentialIndex: 0)
                    results.add(r)
                    _ = try brewsterAngle(incident: -1.0, transmitted: 1.5)
                } catch let error as ThinfilmError {
                    if error.field != "incident" { failures.add(error.description) }
                } catch {
                    failures.add("\(error)")
                }
            }
        }
        XCTAssertEqual(results.all.count, 8000)
        XCTAssertTrue(results.all.allSatisfy { $0 == expected })
        XCTAssertTrue(failures.all.isEmpty, "\(failures.all)")
    }
}
