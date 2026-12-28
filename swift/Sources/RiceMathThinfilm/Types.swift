// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathThinfilm

/// The kind of a failed call.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1, noValue, nullPointer, panic, unknownError
    case badStdDev, badCorrelation, unavailable
}

/// The polarization of the light: S or P.
public enum Polarization: Int32, Sendable {
    case s = 0
    case p = 1
}

/// An error of the library. It holds the kind, the argument name and the reason.
public struct ThinfilmError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let kindName: String
    public let code: Int32
    public let position: Int?
    public let field: String
    public let reason: String
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    init(code: Int32, detail: rm_thinfilm_error_detail) {
        self.code = code
        kind = ErrorKind(rawValue: rm_thinfilm_error_kind(code)) ?? .unknownError
        kindName = String(cString: rm_thinfilm_error_kind_name(code))
        position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        field = ThinfilmError.text(detail.field)
        reason = ThinfilmError.text(detail.reason)
        set = detail.set
        expected = detail.expected
        found = detail.found
        index = detail.index
        expectedValue = detail.expected_value
        foundValue = detail.found_value
    }

    init(invalidField: String, reason: String) {
        code = Int32(ErrorKind.invalidInput.rawValue)
        kind = .invalidInput
        kindName = "invalid_input"
        position = nil
        field = invalidField
        self.reason = reason
        set = 0
        expected = 0
        found = 0
        index = 0
        expectedValue = 0
        foundValue = 0
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    public var description: String { "\(kind) (\(kindName)): \(field): \(reason)" }
}

func requireCount<T>(_ array: [T], _ count: Int, _ field: String) throws {
    if array.count != count {
        let reason = "needs exactly \(count) values, found \(array.count)"
        throw ThinfilmError(invalidField: field, reason: reason)
    }
}

func requireSame(_ counts: [Int], _ field: String) throws {
    if Set(counts).count > 1 {
        throw ThinfilmError(invalidField: field, reason: "the arrays differ in length")
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_thinfilm_version())
}

/// The kind of a note of an uncertain result.
public enum NoteKind: Int32, Sendable {
    case nearLimit = 1
    case unavailable = 2
}

/// A note of an uncertain result: the kind, the input that causes it and a text.
public struct Note: Sendable, Equatable {
    public let kind: NoteKind
    public let inputPosition: Int
    public let text: String

    init?(code: Int32) {
        guard code != 0, let kind = NoteKind(rawValue: code & 255) else { return nil }
        self.kind = kind
        inputPosition = Int(code >> 8) - 1
        text = String(cString: rm_thinfilm_uncertain_note_text(code))
    }
}

public struct Complex: Sendable, Equatable {
    public var re: Double
    public var im: Double
    public init(re: Double, im: Double) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_thinfilm_complex) {
        re = c.re
        im = c.im
    }
    var c: rm_thinfilm_complex { rm_thinfilm_complex(re: re, im: im) }
}

public struct Layer: Sendable, Equatable {
    public var index: Complex
    public var thickness: Double
    public init(index: Complex, thickness: Double) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_layer {
        rm_thinfilm_layer(index: index.c, thickness: thickness)
    }
}

public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    public static func exact(_ value: Double) -> Measured {
        Measured(value: value, stdDev: 0)
    }
    var c: rm_thinfilm_measured { rm_thinfilm_measured(value: value, std_dev: stdDev) }
}

public struct MeasuredComplex: Sendable, Equatable {
    public var re: Measured
    public var im: Measured
    public init(re: Measured, im: Measured) {
        self.re = re
        self.im = im
    }
    var c: rm_thinfilm_measured_complex {
        rm_thinfilm_measured_complex(re: re.c, im: im.c)
    }
}

public struct MeasuredLayer: Sendable, Equatable {
    public var index: MeasuredComplex
    public var thickness: Measured
    public init(index: MeasuredComplex, thickness: Measured) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_measured_layer {
        rm_thinfilm_measured_layer(index: index.c, thickness: thickness.c)
    }
}

public struct UncertainResult: Sendable {
    public let value: Double
    public let stdDev: Double
    public let note: Note?
    init(_ m: rm_thinfilm_measured, _ code: Int32) {
        value = m.value
        stdDev = m.std_dev
        note = Note(code: code)
    }
}

public struct UncertainComplex: Sendable {
    public let re: UncertainResult
    public let im: UncertainResult
    init(_ m: rm_thinfilm_measured_complex, _ notes: [Int32]) {
        re = UncertainResult(m.re, notes[0])
        im = UncertainResult(m.im, notes[1])
    }
}

public struct ComplexF32: Sendable, Equatable {
    public var re: Float
    public var im: Float
    public init(re: Float, im: Float) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_thinfilm_complex_f32) {
        re = c.re
        im = c.im
    }
    var c: rm_thinfilm_complex_f32 { rm_thinfilm_complex_f32(re: re, im: im) }
}

public struct LayerF32: Sendable, Equatable {
    public var index: ComplexF32
    public var thickness: Float
    public init(index: ComplexF32, thickness: Float) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_layer_f32 {
        rm_thinfilm_layer_f32(index: index.c, thickness: thickness)
    }
}

public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    public static func exact(_ value: Float) -> MeasuredF32 {
        MeasuredF32(value: value, stdDev: 0)
    }
    var c: rm_thinfilm_measured_f32 { rm_thinfilm_measured_f32(value: value, std_dev: stdDev) }
}

public struct MeasuredComplexF32: Sendable, Equatable {
    public var re: MeasuredF32
    public var im: MeasuredF32
    public init(re: MeasuredF32, im: MeasuredF32) {
        self.re = re
        self.im = im
    }
    var c: rm_thinfilm_measured_complex_f32 {
        rm_thinfilm_measured_complex_f32(re: re.c, im: im.c)
    }
}

public struct MeasuredLayerF32: Sendable, Equatable {
    public var index: MeasuredComplexF32
    public var thickness: MeasuredF32
    public init(index: MeasuredComplexF32, thickness: MeasuredF32) {
        self.index = index
        self.thickness = thickness
    }
    var c: rm_thinfilm_measured_layer_f32 {
        rm_thinfilm_measured_layer_f32(index: index.c, thickness: thickness.c)
    }
}

public struct UncertainResultF32: Sendable {
    public let value: Float
    public let stdDev: Float
    public let note: Note?
    init(_ m: rm_thinfilm_measured_f32, _ code: Int32) {
        value = m.value
        stdDev = m.std_dev
        note = Note(code: code)
    }
}

public struct UncertainComplexF32: Sendable {
    public let re: UncertainResultF32
    public let im: UncertainResultF32
    init(_ m: rm_thinfilm_measured_complex_f32, _ notes: [Int32]) {
        re = UncertainResultF32(m.re, notes[0])
        im = UncertainResultF32(m.im, notes[1])
    }
}
