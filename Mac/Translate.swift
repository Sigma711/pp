import Foundation

struct Language {
    let code, name, label: String
    static let list: [Language] = {
        guard let url = Bundle.main.url(forResource: "languages", withExtension: "tsv"),
            let data = try? String(contentsOf: url, encoding: .utf8)
        else { return [] }
        return data.split(separator: "\n").compactMap {
            let fields = $0.split(separator: "\t").map(String.init)
            guard fields.count == 3 else { return nil }
            return Language(code: fields[0], name: fields[1], label: fields[2])
        }
    }()
}

enum Translator {
    static func run(_ text: String, _ lang: String, _ id: UInt64) -> String? {
        guard let dir = Bundle.main.resourceURL?.appendingPathComponent("Engine").path,
            let result = pp_translate(id, dir, text, lang)
        else { return nil }
        defer { pp_free(result) }
        return String(validatingCString: result)
    }
}
