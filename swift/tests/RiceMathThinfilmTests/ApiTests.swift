import XCTest
import RiceMathThinfilm

final class ApiTests: XCTestCase {
    let air = Complex(re: 1.0, im: 0.0)
    let glass = Complex(re: 1.5, im: 0.0)

    func testPlainResultsDoubleAndFloat() throws {
        let r = try interfaceReflectance(
            polarization: .s, incident: air, transmitted: glass, tangentialIndex: 0.0)
        XCTAssertEqual(r, 0.04, accuracy: 1e-12)
        let f = try interfaceReflectance(
            polarization: .s, incident: ComplexF32(re: 1, im: 0),
            transmitted: ComplexF32(re: 1.5, im: 0), tangentialIndex: Float(0))
        XCTAssertEqual(Double(f), 0.04, accuracy: 1e-6)
    }

    func testArrayResultsAndStacks() throws {
        let psi = try ellipsometricAngles(rP: Complex(re: 0.3, im: 0.1), rS: Complex(re: -0.5, im: 0.2))
        XCTAssertEqual(psi.count, 2)
        let layers = [Layer(index: Complex(re: 2.0, im: 0.0), thickness: 100.0)]
        let r = try stackReflectance(
            polarization: .p, ambient: 1.0, layers: layers, substrate: glass,
            wavelength: 550.0, angle: 0.3)
        XCTAssertTrue(r > 0 && r < 1)
        let w: [Double] = [1, 2, 3]
        let sums = try tristimulus(spectrum: [Double](repeating: 1, count: 3),
                                   xWeights: w, yWeights: w, zWeights: w)
        XCTAssertEqual(sums.count, 3)
    }

    func testErrorKindFieldAndPosition() {
        XCTAssertThrowsError(try brewsterAngle(incident: -1.0, transmitted: 1.5)) { error in
            guard let e = error as? ThinfilmError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "incident")
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testLengthErrorsBeforeTheCall() {
        XCTAssertThrowsError(try chromaticity(xyz: [Double]([1, 2]))) { error in
            XCTAssertEqual((error as? ThinfilmError)?.field, "xyz")
        }
        XCTAssertThrowsError(try tristimulus(
            spectrum: [Double]([1]), xWeights: [Double]([1, 2]), yWeights: [Double]([1]),
            zWeights: [Double]([1]))) { error in
            XCTAssertEqual((error as? ThinfilmError)?.kind, .invalidInput)
        }
    }

    func testUncertainResultAndBadStdDev() throws {
        let a = try brewsterAngle(
            incident: Measured(value: 1.0, stdDev: 0.01), transmitted: Measured.exact(1.5))
        XCTAssertEqual(a.value, try brewsterAngle(incident: 1.0, transmitted: 1.5))
        XCTAssertGreaterThan(a.stdDev, 0)
        XCTAssertNil(a.note)
        XCTAssertThrowsError(try brewsterAngle(
            incident: Measured(value: 1.0, stdDev: -1.0), transmitted: Measured.exact(1.5))) { error in
            XCTAssertEqual((error as? ThinfilmError)?.kind, .badStdDev)
        }
        let c = try fresnelReflection(
            polarization: .s, incident: MeasuredComplex(re: .exact(1), im: .exact(0)),
            transmitted: MeasuredComplex(re: .exact(1.5), im: .exact(0)), tangentialIndex: .exact(0))
        XCTAssertEqual(c.re.stdDev, 0)
    }

    func testVersionText() {
        XCTAssertFalse(libraryVersion().isEmpty)
    }
}
