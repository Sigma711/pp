import AppKit

if CommandLine.arguments.contains("--self-test") {
    guard Language.list.count == 102,
        let result = Translator.run("Commit the transaction.", "Chinese", pp_next())
    else { exit(1) }
    guard result.unicodeScalars.contains(where: { (0x4E00...0x9FFF).contains($0.value) }),
        let english = Translator.run(result, "English", pp_next()),
        english.lowercased().contains("transaction"),
        let translated = Translator.run("Please open https://example.org.", "French", pp_next()),
        translated.contains("https://example.org"), translated.lowercased().contains("ouvr")
    else { exit(2) }
    print(result, english, translated, separator: "\n")
    exit(0)
}
if CommandLine.arguments.contains("--test-document") {
    guard let path = CommandLine.arguments.last,
        let content = try? String(contentsOfFile: path, encoding: .utf8)
    else { exit(4) }
    let passage = content.trimmingCharacters(in: .whitespacesAndNewlines)
    let sections = (1...5).map { "Report number \($0 + 7000). " + passage }
    let source = sections.joined(separator: "\n\n")
    for context in [true, false] {
        guard let output = Translator.run(source, "Chinese", pp_next(), context: context),
            (1...5).allSatisfy({ output.components(separatedBy: String($0 + 7000)).count == 2 })
        else {
            print("Document translation failed with context = \(context)")
            exit(3)
        }
        print(
            "Document translated: \(source.utf8.count) bytes, context = \(context), \(output.count) characters"
        )
    }
    exit(0)
}
MainActor.assumeIsolated {
    let application = NSApplication.shared
    let delegate = App()
    application.delegate = delegate
    withExtendedLifetime(delegate) { application.run() }
}
