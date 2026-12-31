import Darwin
import Foundation

private struct CheckFailed: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

private func check(_ condition: @autoclosure () -> Bool, _ message: String) throws {
    if !condition() { throw CheckFailed(message: message) }
}

@MainActor
private func expectFailure(_ message: String, _ operation: () async throws -> Void) async throws {
    do {
        try await operation()
    } catch let error as CheckFailed {
        throw error
    } catch {
        return
    }
    throw CheckFailed(message: message)
}

@main
@MainActor
enum Tests {
    static func main() async {
        let root = URL(filePath: CommandLine.arguments[1], directoryHint: .isDirectory)
            .resolvingSymlinksInPath()
        do {
            try await loginReadback(root.appending(path: "login"))
            try await uninstallOrderAndScope(root.appending(path: "uninstall"))
            try await uninstallFailures(root.appending(path: "blocked"))
            try await mappingOwnership(root.appending(path: "ownership"))
            try await mappingRecovery(root.appending(path: "recovery"))
            print("Passed: login readback, uninstall scope and failures, mapping ownership and recovery")
        } catch {
            FileHandle.standardError.write(
                Data("Lifecycle test failed: \(error.localizedDescription)\n".utf8))
            exit(EXIT_FAILURE)
        }
    }

    private static func loginReadback(_ directory: URL) async throws {
        let login = LoginFixture()
        let bundle = try makeApp(at: directory)
        let lifecycle = Lifecycle(
            loginItem: login.item, bundle: { bundle }, trash: { _ in }, clearPreferences: { _ in })

        try await lifecycle.setLogin(false)
        try await lifecycle.setLogin(true)
        try await lifecycle.setLogin(true)
        try check(
            lifecycle.loginRequiresApproval && !lifecycle.loginEnabled,
            "Approval must be separate from enabled")
        try check(
            login.registrations == 1 && login.unregistrations == 0,
            "An unchanged registration must be idempotent")

        login.status = .enabled
        try check(
            lifecycle.loginEnabled && !lifecycle.loginRequiresApproval,
            "System Settings changes must be read back")
        login.onUnregister = {
            try check(lifecycle.pending, "Unregister must keep the operation pending")
            try await expectFailure("Another login change ran during unregister") {
                try await lifecycle.setLogin(true)
            }
        }
        defer { login.onUnregister = {} }
        try await lifecycle.setLogin(false)
        try check(
            !lifecycle.loginEnabled && !lifecycle.pending,
            "Unregister must refresh state and release the operation")

        login.registrationResult = .notRegistered
        try await expectFailure("An unconfirmed registration was accepted") {
            try await lifecycle.setLogin(true)
        }
        try check(!lifecycle.pending, "Failed verification must release the operation")
    }

    private static func uninstallOrderAndScope(_ directory: URL) async throws {
        let bundle = try makeApp(at: directory)
        let support = directory.appending(path: "support", directoryHint: .isDirectory)
        let keyboard = KeyboardFixture()
        let mapping = keyboard.mapping(at: support)
        try mapping.enable()

        let unrelated = support.appending(path: "unrelated")
        let lock = support.appending(path: "mic-mapping.lock")
        let contents = Data("keep".utf8)
        try contents.write(to: unrelated)
        let login = LoginFixture()
        login.status = .requiresApproval
        var events: [String] = []
        login.onUnregister = { events.append("unregister") }
        keyboard.onWrite = { _ in events.append("restore") }
        let lifecycle = Lifecycle(
            loginItem: login.item, bundle: { bundle },
            trash: { app in
                try check(
                    app == bundle.bundleURL.standardizedFileURL, "Uninstall selected the wrong application")
                try check(!mapping.enabled, "Mapping state survived until trash")
                try check(!FileManager.default.fileExists(atPath: lock.path), "Lock survived until trash")
                events.append("trash")
            },
            clearPreferences: { events.append("preferences:\($0)") }
        )

        try await lifecycle.uninstall(mapping)
        try check(
            events == ["unregister", "restore", "trash", "preferences:local.lilt.mac"],
            "Wrong uninstall order or domain")
        try check(
            keyboard.mappings == [KeyboardFixture.userMapping],
            "Uninstall altered an unrelated keyboard mapping")
        let remaining = try Data(contentsOf: unrelated)
        try check(remaining == contents, "Uninstall touched unrelated Application Support data")
    }

    private static func uninstallFailures(_ directory: URL) async throws {
        let bundle = try makeApp(at: directory)
        let wrongBundle = try makeApp(at: directory.appending(path: "other"), id: "test.other.app")
        let support = directory.appending(path: "support", directoryHint: .isDirectory)
        let keyboard = KeyboardFixture()
        let mapping = keyboard.mapping(at: support)
        try mapping.enable()
        let login = LoginFixture()
        login.status = .enabled
        var currentBundle = wrongBundle
        var trashAttempts = 0
        var preferenceChanges = 0
        let lifecycle = Lifecycle(
            loginItem: login.item, bundle: { currentBundle },
            trash: { _ in
                trashAttempts += 1
                throw FixtureError.rejected
            },
            clearPreferences: { _ in preferenceChanges += 1 }
        )

        try await expectFailure("A different app was accepted for uninstall") {
            try await lifecycle.uninstall(mapping)
        }
        try check(login.unregistrations == 0, "Invalid bundle changed login settings")

        currentBundle = bundle
        login.onUnregister = { throw FixtureError.rejected }
        try await expectFailure("Uninstall ignored a login item failure") {
            try await lifecycle.uninstall(mapping)
        }
        try check(mapping.enabled && trashAttempts == 0, "Login failure ran later uninstall steps")
        login.onUnregister = {}

        keyboard.readable = false
        try await expectFailure("Uninstall ignored an unreadable keyboard") {
            try await lifecycle.uninstall(mapping)
        }
        try check(
            mapping.enabled && trashAttempts == 0,
            "Failed keyboard recovery lost the journal or reached trash")
        keyboard.readable = true

        let lock = support.appending(path: "mic-mapping.lock")
        let descriptor = open(lock.path, O_RDWR)
        try check(descriptor >= 0, "Could not open the fixture lock")
        defer { close(descriptor) }
        try check(flock(descriptor, LOCK_EX | LOCK_NB) == 0, "Could not hold the fixture lock")
        try await expectFailure("Uninstall ignored a held lock") { try await lifecycle.uninstall(mapping) }
        try check(mapping.enabled && trashAttempts == 0, "Held lock did not block uninstall")
        try check(flock(descriptor, LOCK_UN) == 0, "Could not release the fixture lock")

        try await expectFailure("Uninstall ignored a trash failure") {
            try await lifecycle.uninstall(mapping)
        }
        try check(
            trashAttempts == 1 && preferenceChanges == 0 && !lifecycle.pending,
            "Trash failure cleared preferences or left the operation pending")
    }

    private static func mappingOwnership(_ directory: URL) async throws {
        let keyboard = KeyboardFixture()
        let mapping = keyboard.mapping(at: directory)
        let user = KeyboardFixture.userMapping
        let later = KeyboardFixture.Mapping(source: 3, destination: 4)
        try mapping.enable()
        try check(
            mapping.enabled && keyboard.mappings == [user, KeyboardFixture.micMapping],
            "Enable lost an existing mapping")
        keyboard.mappings.append(later)
        try mapping.restore()
        try check(
            !mapping.enabled && keyboard.mappings == [user, later], "Restore removed a mapping PP did not own"
        )

        keyboard.mappings = [KeyboardFixture.micMapping]
        let priorWrites = keyboard.writes
        try await expectFailure("A pre-existing mic mapping was adopted") { try mapping.enable() }
        try check(!mapping.enabled && keyboard.writes == priorWrites, "A conflict changed keyboard state")
    }

    private static func mappingRecovery(_ directory: URL) async throws {
        let keyboard = KeyboardFixture()
        let mapping = keyboard.mapping(at: directory)
        keyboard.writesTakeEffect = false
        try await expectFailure("Enable accepted an unapplied write") { try mapping.enable() }
        try check(
            !mapping.enabled && keyboard.mappings == [KeyboardFixture.userMapping],
            "Failed enable did not roll back")

        keyboard.writesTakeEffect = true
        try mapping.enable()
        keyboard.boot = "test-next-boot-session"
        let priorReads = keyboard.reads
        let priorWrites = keyboard.writes
        try mapping.restore()
        try check(
            !mapping.enabled && keyboard.reads == priorReads && keyboard.writes == priorWrites,
            "Recovery from an earlier boot accessed current keyboard mappings")
    }
}
