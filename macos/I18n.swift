import Foundation

enum I18n {
    static let supported = ["en", "zh-Hans", "zh-Hant", "es", "fr"]
    static var override: String? {
        get { UserDefaults.standard.string(forKey: "interfaceLanguage") }
        set { UserDefaults.standard.set(newValue, forKey: "interfaceLanguage") }
    }
    static var code: String {
        if let override, supported.contains(override) { return override }
        return Bundle.preferredLocalizations(from: supported).first ?? "en"
    }
    static var locale: Locale { Locale(identifier: code) }

    static func string(_ key: String, language: String) -> String {
        guard let path = Bundle.main.path(forResource: language, ofType: "lproj"),
            let bundle = Bundle(path: path)
        else { return key }
        for table in ["Localizable", "Errors", "Updates", "Preferences", "Shortcut"] {
            let value = bundle.localizedString(forKey: key, value: "__missing__", table: table)
            if value != "__missing__" { return value }
        }
        return key
    }
}

func T(_ key: String, _ args: String...) -> String {
    let format = I18n.string(key, language: I18n.code)
    return args.isEmpty ? format : String(format: format, arguments: args)
}
