import Foundation

/// The root folder of the repository, found from the path of this file.
func repositoryRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

/// Read a text file. A missing file is a failure of the test, not a skip.
func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// Collect the values of a numbers column such as `1.0;1.5`.
func numbers(_ text: String) -> [Double] {
    text.split(separator: ";").map { Double($0)! }
}

/// The comparison of the Java replay: relative to one plus the expected size.
func close(_ a: Double, _ b: Double, _ tolerance: Double) -> Bool {
    abs(a - b) <= tolerance * (1.0 + abs(b))
}

/// A box that four threads write to, one lock for all writes.
final class Collector<T: Sendable>: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [T] = []
    func add(_ item: T) {
        lock.lock()
        items.append(item)
        lock.unlock()
    }
    var all: [T] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}
