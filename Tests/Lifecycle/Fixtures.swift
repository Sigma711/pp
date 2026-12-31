import Foundation
import ServiceManagement

enum FixtureError: Error {
    case rejected
    case unexpectedCommand([String])
    case missingBundle(URL)
}

@MainActor
final class LoginFixture {
    var status: SMAppService.Status = .notRegistered
    var registrationResult: SMAppService.Status = .requiresApproval
    var onUnregister: () async throws -> Void = {}
    private(set) var registrations = 0
    private(set) var unregistrations = 0

    var item: Lifecycle.LoginItem {
        Lifecycle.LoginItem(
            status: { self.status },
            register: {
                self.registrations += 1
                self.status = self.registrationResult
            },
            unregister: {
                self.unregistrations += 1
                try await self.onUnregister()
                self.status = .notRegistered
            }
        )
    }
}

@MainActor
final class KeyboardFixture {
    struct Mapping: Codable, Equatable {
        let source: UInt64
        let destination: UInt64

        enum CodingKeys: String, CodingKey {
            case source = "HIDKeyboardModifierMappingSrc"
            case destination = "HIDKeyboardModifierMappingDst"
        }
    }

    static let userMapping = Mapping(source: 0x7_0000_0039, destination: 0x7_0000_00E0)
    static let micMapping = Mapping(source: 0xC_0000_00CF, destination: 0x7_0000_003E)
    var boot = "test-boot-session"
    var mappings = [userMapping]
    var readable = true
    var writesTakeEffect = true
    var onWrite: ([Mapping]) -> Void = { _ in }
    private(set) var reads = 0
    private(set) var writes = 0

    func mapping(at directory: URL) -> MicMapping {
        MicMapping(directory: directory, run: run, bootSession: { self.boot })
    }

    private func run(_ arguments: [String]) throws -> String {
        if arguments == ["list", "--ndjson", "--matching", "keyboard"] {
            return
                #"{"type":"service","IORegistryEntryID":42,"Product":"Fixture Keyboard","ProductID":1,"VendorID":2,"LocationID":3,"Transport":"USB","PrimaryUsagePage":1,"PrimaryUsage":6}"#
        }
        guard arguments.count == 5, arguments[0] == "property", arguments[1] == "--matching" else {
            throw FixtureError.unexpectedCommand(arguments)
        }
        if arguments[3] == "--get", arguments[4] == "UserKeyMapping" {
            reads += 1
            guard readable else { return "" }
            let entries = mappings.map {
                "{ HIDKeyboardModifierMappingSrc = \($0.source); HIDKeyboardModifierMappingDst = \($0.destination); }"
            }
            return "RegistryID Key Value\n2a UserKeyMapping (\n\(entries.joined(separator: ",\n"))\n)"
        }
        guard arguments[3] == "--set",
            let next = try JSONDecoder().decode(
                [String: [Mapping]].self,
                from: Data(arguments[4].utf8))["UserKeyMapping"]
        else { throw FixtureError.unexpectedCommand(arguments) }
        writes += 1
        if writesTakeEffect { mappings = next }
        onWrite(next)
        return ""
    }
}

func makeApp(at directory: URL, id: String = "local.lilt.mac") throws -> Bundle {
    let app = directory.appending(path: "PP.app", directoryHint: .isDirectory)
    let contents = app.appending(path: "Contents", directoryHint: .isDirectory)
    try FileManager.default.createDirectory(at: contents, withIntermediateDirectories: true)
    let info = try PropertyListSerialization.data(
        fromPropertyList: ["CFBundleIdentifier": id, "CFBundlePackageType": "APPL"], format: .xml, options: 0
    )
    try info.write(to: contents.appending(path: "Info.plist"))
    guard let bundle = Bundle(url: app) else { throw FixtureError.missingBundle(app) }
    return bundle
}
