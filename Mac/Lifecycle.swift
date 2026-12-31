import Foundation
import ServiceManagement

@MainActor
final class Lifecycle {
    // The original identifier owns the existing login item and preferences.
    private static let bundleID = "local.lilt.mac"

    struct LoginItem {
        let status: () -> SMAppService.Status
        let register: () throws -> Void
        let unregister: () async throws -> Void
    }

    private static let system = Lifecycle(
        loginItem: LoginItem(
            status: { SMAppService.mainApp.status },
            register: { try SMAppService.mainApp.register() },
            unregister: { try await SMAppService.mainApp.unregister() }
        ),
        bundle: { .main },
        trash: { try FileManager.default.trashItem(at: $0, resultingItemURL: nil) },
        clearPreferences: { UserDefaults.standard.removePersistentDomain(forName: $0) }
    )

    static var pending: Bool { system.pending }
    static var loginEnabled: Bool { system.loginEnabled }
    static var loginRequiresApproval: Bool { system.loginRequiresApproval }

    static func setLogin(_ enabled: Bool) async throws { try await system.setLogin(enabled) }
    static func uninstall(_ mapping: MicMapping) async throws { try await system.uninstall(mapping) }

    private let loginItem: LoginItem
    private let bundle: () -> Bundle
    private let trash: (URL) throws -> Void
    private let clearPreferences: (String) -> Void

    init(
        loginItem: LoginItem, bundle: @escaping () -> Bundle, trash: @escaping (URL) throws -> Void,
        clearPreferences: @escaping (String) -> Void
    ) {
        self.loginItem = loginItem
        self.bundle = bundle
        self.trash = trash
        self.clearPreferences = clearPreferences
    }

    private(set) var pending = false
    var loginEnabled: Bool { loginItem.status() == .enabled }
    var loginRequiresApproval: Bool { loginItem.status() == .requiresApproval }

    func setLogin(_ enabled: Bool) async throws {
        guard !pending else { throw Failure.inProgress }
        pending = true
        defer { pending = false }
        try await updateLogin(enabled)
    }

    func uninstall(_ mapping: MicMapping) async throws {
        guard !pending else { throw Failure.inProgress }
        pending = true
        defer { pending = false }

        let bundle = self.bundle()
        let app = bundle.bundleURL.standardizedFileURL
        guard bundle.bundleIdentifier == Self.bundleID,
            bundle.object(forInfoDictionaryKey: "CFBundlePackageType") as? String == "APPL",
            app.pathExtension.lowercased() == "app",
            app == app.resolvingSymlinksInPath().standardizedFileURL
        else { throw Failure.invalidBundle }

        try await updateLogin(false)
        try mapping.restoreForUninstall()
        try trash(app)
        clearPreferences(Self.bundleID)
    }

    private func updateLogin(_ enabled: Bool) async throws {
        func reachedRequestedState() -> Bool {
            switch loginItem.status() {
            case .enabled, .requiresApproval: return enabled
            case .notRegistered, .notFound: return !enabled
            @unknown default: return false
            }
        }

        guard !reachedRequestedState() else { return }
        do {
            if enabled { try loginItem.register() } else { try await loginItem.unregister() }
        } catch {
            // System Settings can change the registration while the request is outstanding.
            if !reachedRequestedState() { throw error }
        }
        guard reachedRequestedState() else { throw Failure.loginVerification }
    }

    private enum Failure: LocalizedError {
        case inProgress, invalidBundle, loginVerification

        var errorDescription: String? {
            switch self {
            case .inProgress: return "PP 正在处理另一项设置，请稍后重试。"
            case .invalidBundle: return "无法确认当前运行的 PP 应用包，已停止卸载。"
            case .loginVerification: return "macOS 未确认登录项变更，请查看系统设置中的登录项。"
            }
        }
    }
}
