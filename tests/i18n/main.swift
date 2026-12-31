import Foundation

func table(_ name: String, _ language: String) throws -> [String: String] {
    let url = Bundle.main.resourceURL!.appendingPathComponent("\(language).lproj/\(name).strings")
    let data = try Data(contentsOf: url)
    return try PropertyListSerialization.propertyList(from: data, format: nil) as! [String: String]
}

for name in ["Localizable", "Errors", "Updates", "Preferences", "Shortcut", "ServicesMenu", "InfoPlist"] {
    let base = try table(name, "en")
    precondition(!base.isEmpty)
    for language in I18n.supported {
        let entries = try table(name, language)
        precondition(entries.keys == base.keys, "Key mismatch in \(language)/\(name)")
        for (key, value) in entries {
            precondition(!value.isEmpty)
            precondition(
                value.components(separatedBy: "%@").count == base[key]!.components(separatedBy: "%@").count)
            if name != "InfoPlist" && name != "ServicesMenu" {
                precondition(
                    I18n.string(key, language: language) == value,
                    "Wrong translation for \(key) in \(language)")
            }
        }
    }
    print("Verified \(base.count) \(name) entries in \(I18n.supported.count) locales")
}

precondition(I18n.preferredLanguage(["ms-MY", "en"]) == "id")
precondition(I18n.preferredLanguage(["id-ID", "en"]) == "id")
precondition(I18n.preferredLanguage(["de-DE", "ms-MY"]) == "de")
precondition(I18n.supported.count == 13 && !I18n.supported.contains("ms"))
