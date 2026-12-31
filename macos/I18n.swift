import Foundation
import SwiftUI

extension View {
    func localizedInterface() -> some View {
        environment(\.locale, I18n.locale)
            .environment(\.layoutDirection, I18n.rightToLeft ? .rightToLeft : .leftToRight)
    }
}

enum I18n {
    static let supported = [
        "en", "zh-Hans", "zh-Hant", "es", "fr", "pt", "de", "ru", "ar", "fa", "id", "ja", "ko",
    ]
    static var override: String? {
        get { UserDefaults.standard.string(forKey: "interfaceLanguage") }
        set { UserDefaults.standard.set(newValue, forKey: "interfaceLanguage") }
    }
    static var code: String {
        if let override, supported.contains(override) { return override }
        return preferredLanguage(Locale.preferredLanguages)
    }

    static func preferredLanguage(_ preferences: [String]) -> String {
        let languages = preferences.map {
            Locale(identifier: $0).language.languageCode?.identifier == "ms" ? "id" : $0
        }
        return Bundle.preferredLocalizations(from: supported, forPreferences: languages).first ?? "en"
    }
    static var rightToLeft: Bool { locale.language.characterDirection == .rightToLeft }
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

func localizedText(_ key: String, _ args: String...) -> String {
    let format = I18n.string(key, language: I18n.code)
    return args.isEmpty ? format : String(format: format, arguments: args)
}
