import AppKit

if CommandLine.arguments.contains("--self-test") {
    guard Language.list.count == 102,
        let result = Translator.run("Commit the transaction.", "Chinese", pp_next())
    else { exit(1) }
    guard result.contains("提交"), result.contains("事务"),
        let english = Translator.run("请打开 https://example.org。", "English", pp_next()),
        english.contains("https://example.org"), english.lowercased().contains("open"),
        let japanese = Translator.run("Thank you very much.", "Japanese", pp_next()),
        japanese.contains("ありがとう")
    else { exit(2) }
    print(result, english, japanese, separator: "\n")
    exit(0)
}
MainActor.assumeIsolated {
    let application = NSApplication.shared
    let delegate = App()
    application.delegate = delegate
    withExtendedLifetime(delegate) { application.run() }
}
