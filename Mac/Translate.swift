import Foundation

struct Language {
    let code, name: String
    var label: String {
        I18n.locale.localizedString(forIdentifier: code == "zh-TR" ? "zh-Hant" : code) ?? name
    }
    static let list: [Language] = {
        guard let url = Bundle.main.url(forResource: "languages", withExtension: "tsv"),
            let data = try? String(contentsOf: url, encoding: .utf8)
        else { return [] }
        return data.split(separator: "\n").compactMap {
            let fields = $0.split(separator: "\t").map(String.init)
            guard fields.count == 2 else { return nil }
            return Language(code: fields[0], name: fields[1])
        }
    }()
}

enum Translator {
    static func run(_ text: String, _ lang: String, _ id: UInt64, context: Bool = true) -> String? {
        guard let dir = Bundle.main.resourceURL?.appendingPathComponent("Engine").path,
            !text.utf8.contains(0), let result = pp_translate(id, dir, text, lang, context)
        else { return nil }
        defer { pp_free(result) }
        return String(validatingCString: result)
    }
}
