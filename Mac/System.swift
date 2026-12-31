import Foundation
import ServiceManagement

@_cdecl("pp_system_login_status")
public func systemLoginStatus() -> Int32 {
    switch SMAppService.mainApp.status {
    case .notRegistered, .notFound: return 0
    case .enabled: return 1
    case .requiresApproval: return 2
    @unknown default: return -1
    }
}

@_cdecl("pp_system_set_login")
public func systemSetLogin(_ enabled: Bool) -> Bool {
    do {
        if enabled { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        return true
    } catch {
        return false
    }
}

@_cdecl("pp_system_string")
public func systemString(_ field: Int32, _ buffer: UnsafeMutablePointer<UInt8>?, _ capacity: Int) -> Int {
    let string: String
    switch field {
    case 0: string = URL.applicationSupportDirectory.path
    case 1: string = Bundle.main.bundleURL.standardizedFileURL.path
    case 2: string = Bundle.main.bundleIdentifier ?? ""
    case 3: string = Bundle.main.object(forInfoDictionaryKey: "CFBundlePackageType") as? String ?? ""
    default: return 0
    }
    let bytes = Array(string.utf8)
    if let buffer, capacity >= bytes.count {
        for (index, byte) in bytes.enumerated() { buffer[index] = byte }
    }
    return bytes.count
}

@_cdecl("pp_system_trash")
public func systemTrash(_ path: UnsafePointer<CChar>) -> Bool {
    do {
        try FileManager.default.trashItem(at: URL(filePath: String(cString: path)), resultingItemURL: nil)
        return true
    } catch {
        return false
    }
}

@_cdecl("pp_system_clear_preferences")
public func systemClearPreferences(_ domain: UnsafePointer<CChar>) {
    UserDefaults.standard.removePersistentDomain(forName: String(cString: domain))
}

@_cdecl("pp_system_open_login_settings")
public func systemOpenLoginSettings() {
    SMAppService.openSystemSettingsLoginItems()
}
