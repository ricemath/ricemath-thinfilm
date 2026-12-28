import Foundation
import RiceMathThinfilm

func short(_ x: Double) -> Double {
    (x * 1_000_000).rounded() / 1_000_000
}

let reflected = try interfaceReflectance(
    polarization: .s,
    incident: Complex(re: 1.0, im: 0.0),
    transmitted: Complex(re: 1.5, im: 0.0),
    tangentialIndex: 0.0)
print("Reflectance: \(short(reflected))")

let angle = try brewsterAngle(
    incident: Measured(value: 1.0, stdDev: 0.01),
    transmitted: Measured(value: 1.5, stdDev: 0.02))
print("Brewster angle: \(short(angle.value)) +- \(short(angle.stdDev)) rad")
print("Note: \(angle.note?.text ?? "none")")

do {
    _ = try brewsterAngle(incident: -1.0, transmitted: 1.5)
} catch let error as ThinfilmError {
    print("\(error.kind): \(error.field)")
}
