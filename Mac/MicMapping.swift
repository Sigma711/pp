import Darwin
import Foundation

@MainActor
final class MicMapping {
    private struct Pair: Codable, Equatable {
        let source: UInt64
        let destination: UInt64

        enum CodingKeys: String, CodingKey {
            case source = "HIDKeyboardModifierMappingSrc"
            case destination = "HIDKeyboardModifierMappingDst"
        }
    }

    private struct Keyboard: Codable, Equatable {
        let type: String
        let registryID: UInt64
        let product: String
        let productID: UInt64
        let vendorID: UInt64
        let locationID: UInt64
        let transport: String
        let usagePage: UInt64
        let usage: UInt64

        enum CodingKeys: String, CodingKey {
            case type
            case registryID = "IORegistryEntryID"
            case product = "Product"
            case productID = "ProductID"
            case vendorID = "VendorID"
            case locationID = "LocationID"
            case transport = "Transport"
            case usagePage = "PrimaryUsagePage"
            case usage = "PrimaryUsage"
        }

        func matchingArgument() throws -> String {
            let matching: [String: Any] = [
                "Product": product, "ProductID": productID, "VendorID": vendorID,
                "LocationID": locationID, "Transport": transport,
                "PrimaryUsagePage": usagePage, "PrimaryUsage": usage,
            ]
            return String(decoding: try JSONSerialization.data(withJSONObject: matching), as: UTF8.self)
        }
    }

    private struct Ownership: Codable {
        let bootSession: String
        var keyboards: [Keyboard]
    }

    private enum Failure: LocalizedError {
        case noKeyboard, unreadableMapping, ambiguousKeyboard, conflict, verification, alreadyInProgress,
            bootSession
        case invalidLock
        case hidutil(Int32, String)

        var errorDescription: String? {
            switch self {
            case .noKeyboard: return T("PP could not find a keyboard it can remap individually.")
            case .unreadableMapping:
                return T("PP could not read the existing keyboard mapping. Remapping was stopped.")
            case .ambiguousKeyboard:
                return T("PP could not uniquely identify this keyboard. Remapping was stopped.")
            case .conflict: return T("The microphone key or F5 is already used in another keyboard mapping.")
            case .verification: return T("macOS did not confirm the keyboard mapping change.")
            case .alreadyInProgress: return T("Another PP process is working on the keyboard mapping.")
            case .bootSession: return T("PP could not verify the current macOS boot session.")
            case .invalidLock: return T("PP could not verify its keyboard mapping lock file.")
            case .hidutil(let status, let output):
                return output.isEmpty ? T("hidutil failed with exit code %@.", String(status)) : output
            }
        }
    }

    private static let mic = Pair(source: 0xc_0000_00cf, destination: 0x7_0000_003e)
    private let directory: URL
    private let run: ([String]) throws -> String
    private let bootSession: () throws -> String

    init() {
        // Keep the existing location so PP can recover mappings from older versions.
        directory = URL.applicationSupportDirectory.appending(path: "Lilt", directoryHint: .isDirectory)
        run = Self.hidutil
        bootSession = Self.currentBootSession
    }

    init(
        directory: URL, run: @escaping ([String]) throws -> String, bootSession: @escaping () throws -> String
    ) {
        self.directory = directory
        self.run = run
        self.bootSession = bootSession
    }

    private var journal: URL { directory.appending(path: "mic-mapping.json") }
    private var lock: URL { directory.appending(path: "mic-mapping.lock") }

    var enabled: Bool {
        FileManager.default.fileExists(atPath: journal.path)
    }

    func enable() throws {
        try withLock {
            let boot = try bootSession()
            if enabled { try restoreLocked(bootSession: boot) }
            let keyboards = try listKeyboards()
            guard !keyboards.isEmpty else { throw Failure.noKeyboard }

            for keyboard in keyboards {
                guard let mappings = try mappings(on: keyboard) else { throw Failure.ambiguousKeyboard }
                try checkConflicts(in: mappings)
            }

            var ownership = Ownership(bootSession: boot, keyboards: [])
            do {
                for keyboard in keyboards {
                    guard let current = try mappings(on: keyboard) else { throw Failure.ambiguousKeyboard }
                    try checkConflicts(in: current)
                    // Record intent before writing so a process crash can be recovered.
                    ownership.keyboards.append(keyboard)
                    try save(ownership)
                    try replace(current + [Self.mic], on: keyboard)
                }
            } catch {
                if enabled { try restoreLocked(bootSession: boot) }
                throw error
            }
        }
    }

    func restore() throws {
        guard enabled else { return }
        try withLock { try restoreLocked(bootSession: bootSession()) }
    }

    func restoreForUninstall() throws {
        guard directory.standardizedFileURL == directory.resolvingSymlinksInPath().standardizedFileURL else {
            throw Failure.invalidLock
        }
        var file = stat()
        if lstat(lock.path, &file) != 0 {
            guard errno == ENOENT else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
            guard enabled else { return }
        }
        try withLock {
            if enabled { try restoreLocked(bootSession: bootSession()) }
            guard unlink(lock.path) == 0 || errno == ENOENT else {
                throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
            }
        }
    }

    private func restoreLocked(bootSession: String) throws {
        guard enabled else { return }
        var ownership = try JSONDecoder().decode(Ownership.self, from: Data(contentsOf: journal))
        if ownership.bootSession == bootSession {
            let connected = try listKeyboards()
            while let keyboard = ownership.keyboards.last {
                if connected.contains(keyboard) {
                    guard let current = try mappings(on: keyboard) else { throw Failure.ambiguousKeyboard }
                    let ownedEntries = current.filter { $0 == Self.mic }
                    if ownedEntries.count > 1 { throw Failure.ambiguousKeyboard }
                    if !ownedEntries.isEmpty {
                        try replace(current.filter { $0 != Self.mic }, on: keyboard)
                    }
                }
                ownership.keyboards.removeLast()
                try save(ownership)
            }
        }
        try FileManager.default.removeItem(at: journal)
    }

    private func checkConflicts(in mappings: [Pair]) throws {
        if mappings.contains(where: {
            $0.source == Self.mic.source || $0.destination == Self.mic.source
                || $0.source == Self.mic.destination || $0.destination == Self.mic.destination
        }) {
            throw Failure.conflict
        }
    }

    private func listKeyboards() throws -> [Keyboard] {
        let output = try run(["list", "--ndjson", "--matching", "keyboard"])
        let decoder = JSONDecoder()
        return try output.split(whereSeparator: \.isNewline).compactMap { line in
            let data = Data(line.utf8)
            guard let object = try JSONSerialization.jsonObject(with: data) as? [String: Any],
                let type = object["type"] as? String
            else { throw Failure.unreadableMapping }
            return type == "service" ? try decoder.decode(Keyboard.self, from: data) : nil
        }
    }

    private func mappings(on keyboard: Keyboard) throws -> [Pair]? {
        let output = try run([
            "property", "--matching", keyboard.matchingArgument(), "--get", "UserKeyMapping",
        ])
        let response = output.trimmingCharacters(in: .whitespacesAndNewlines)
        if response.isEmpty { return nil }

        let lines = response.split(maxSplits: 1, whereSeparator: \.isNewline)
        let headings = lines.first?.split(whereSeparator: \.isWhitespace)
        guard headings == ["RegistryID", "Key", "Value"], lines.count == 2 else {
            throw Failure.unreadableMapping
        }
        let mappingRows = lines[1].split(whereSeparator: \.isNewline).filter { line in
            let columns = line.split(maxSplits: 2, whereSeparator: \.isWhitespace)
            return columns.count == 3 && columns[1] == "UserKeyMapping"
        }
        guard mappingRows.count == 1 else { throw Failure.ambiguousKeyboard }
        let fields = lines[1].split(maxSplits: 2, whereSeparator: \.isWhitespace)
        guard fields.count == 3, fields[1] == "UserKeyMapping" else { throw Failure.unreadableMapping }
        guard UInt64(fields[0], radix: 16) == keyboard.registryID else { throw Failure.ambiguousKeyboard }
        let raw = String(fields[2]).trimmingCharacters(in: .whitespacesAndNewlines)
        if raw == "(null)" { return [] }

        // CoreFoundation displays an OpenStep array. Reject partial or unknown
        // data so a read failure cannot be mistaken for an empty mapping.
        guard
            let entries = try PropertyListSerialization.propertyList(
                from: Data(raw.utf8), format: nil
            ) as? [[String: Any]]
        else { throw Failure.unreadableMapping }

        return try entries.map { entry in
            func number(_ key: Pair.CodingKeys) -> UInt64? {
                guard let value = entry[key.rawValue] as? String else { return nil }
                return value.lowercased().hasPrefix("0x")
                    ? UInt64(value.dropFirst(2), radix: 16) : UInt64(value)
            }
            guard entry.count == 2, let source = number(.source), let destination = number(.destination)
            else {
                throw Failure.unreadableMapping
            }
            return Pair(source: source, destination: destination)
        }
    }

    private func replace(_ mappings: [Pair], on keyboard: Keyboard) throws {
        let property = String(decoding: try JSONEncoder().encode(["UserKeyMapping": mappings]), as: UTF8.self)
        _ = try run(["property", "--matching", keyboard.matchingArgument(), "--set", property])
        guard try self.mappings(on: keyboard) == mappings else { throw Failure.verification }
    }

    private func save(_ ownership: Ownership) throws {
        try JSONEncoder().encode(ownership).write(to: journal, options: .atomic)
    }

    private func withLock<T>(_ operation: () throws -> T) throws -> T {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let descriptor = open(lock.path, O_CREAT | O_RDWR | O_NOFOLLOW | O_NONBLOCK, 0o600)
        guard descriptor >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        defer { close(descriptor) }
        guard flock(descriptor, LOCK_EX | LOCK_NB) == 0 else { throw Failure.alreadyInProgress }
        var file = stat()
        guard fstat(descriptor, &file) == 0 else {
            throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
        }
        guard file.st_mode & S_IFMT == S_IFREG, file.st_nlink > 0 else { throw Failure.invalidLock }
        return try operation()
    }

    private static func currentBootSession() throws -> String {
        var bytes = [CChar](repeating: 0, count: 64)
        var size = bytes.count
        guard sysctlbyname("kern.bootsessionuuid", &bytes, &size, nil, 0) == 0, size > 1 else {
            throw Failure.bootSession
        }
        return String(cString: bytes)
    }

    private static func hidutil(_ arguments: [String]) throws -> String {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/hidutil")
        process.arguments = arguments
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = pipe
        try process.run()
        let bytes = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        let output = String(decoding: bytes, as: UTF8.self)
        guard process.terminationStatus == 0 else {
            throw Failure.hidutil(
                process.terminationStatus, output.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        return output
    }
}
