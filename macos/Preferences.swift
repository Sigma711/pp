import AppKit
import SwiftUI

enum AppAppearance: String {
    case system, light, dark

    static let key = "appAppearance"

    static var current: Self {
        Self(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .system
    }

    @MainActor func apply() {
        switch self {
        case .system: NSApp.appearance = nil
        case .light: NSApp.appearance = NSAppearance(named: .aqua)
        case .dark: NSApp.appearance = NSAppearance(named: .darkAqua)
        }
    }
}

private struct PreferencesInfo: Decodable {
    struct Language: Decodable {
        let code, name: String
    }

    let languages, voices, interfaceOptions: [Language]
    let routes: [String: String]
    let target, voice, dictationTarget, interfaceCode, frequency: String
    let shortcut, clipboardShortcut: String
    let useContext, translateDictation, mapping, accessibility, connected, audioAllowed: Bool
    let canRemove, automatic, busy: Bool
    let login: Int
}

enum PreferencesPage: CaseIterable {
    case general, translation, dictation, permissions, updates

    var title: String {
        switch self {
        case .general: localizedText("General")
        case .translation: localizedText("Translation Settings")
        case .dictation: localizedText("Dictation")
        case .permissions: localizedText("Permissions")
        case .updates: localizedText("Updates")
        }
    }

    var icon: String {
        switch self {
        case .general: "gearshape"
        case .translation: "character.bubble"
        case .dictation: "mic"
        case .permissions: "lock.shield"
        case .updates: "arrow.down.circle"
        }
    }
}

private final class PreferencesNavigation: ObservableObject {
    @Published var page: PreferencesPage
    @Published var confirmRemoval = false

    init(page: PreferencesPage) {
        self.page = page
    }
}

@MainActor final class Preferences {
    static let shared = Preferences()
    private let navigation: PreferencesNavigation
    private var window: NSWindow?
    private var host: NSHostingController<PreferencesView>?

    init(initialPage: PreferencesPage = .general) {
        navigation = PreferencesNavigation(page: initialPage)
    }

    var isVisible: Bool { window?.isVisible == true }

    static func validate(_ json: String) -> Bool {
        guard let info = try? JSONDecoder().decode(PreferencesInfo.self, from: Data(json.utf8)) else {
            return false
        }
        let languages = Set(info.languages.map(\.code))
        return languages.count == 102 && info.languages.allSatisfy { !$0.name.isEmpty }
            && (info.target.isEmpty || languages.contains(info.target))
            && info.voices.contains { $0.code == info.voice }
            && info.interfaceOptions.map(\.code) == [""] + I18n.supported
            && info.interfaceOptions.allSatisfy { !$0.name.isEmpty }
            && info.interfaceOptions.contains { $0.code == info.interfaceCode }
    }

    func update(
        _ json: String, mode: String,
        present: @MainActor (NSWindow) -> Void = {
            NSApp.activate()
            $0.makeKeyAndOrderFront(nil)
        }, send: @escaping (String) -> Void
    ) {
        guard mode == "show" || isVisible,
            let info = try? JSONDecoder().decode(PreferencesInfo.self, from: Data(json.utf8))
        else { return }
        let view = PreferencesView(info: info, send: send, navigation: navigation)
        if let host {
            host.rootView = view
        } else {
            let controller = NSHostingController(rootView: view)
            host = controller
            let panel = NSWindow(contentViewController: controller)
            panel.styleMask = [.titled, .closable]
            panel.isReleasedWhenClosed = false
            panel.center()
            window = panel
        }
        window?.title = localizedText("Settings")
        if mode == "show", let window { present(window) }
    }
}

private struct PreferencesView: View {
    let info: PreferencesInfo
    let send: (String) -> Void
    @ObservedObject var navigation: PreferencesNavigation
    private var page: PreferencesPage { navigation.page }
    @AppStorage(AppAppearance.key) private var appearance: AppAppearance = .system

    var body: some View {
        HStack(spacing: 0) {
            VStack(spacing: 4) {
                ForEach(PreferencesPage.allCases, id: \.self) { item in
                    Button {
                        navigation.page = item
                    } label: {
                        HStack(spacing: 8) {
                            Image(systemName: item.icon)
                                .frame(width: 18)
                                .foregroundStyle(page == item ? Color.accentColor : Color.secondary)
                                .accessibilityHidden(true)
                            Text(verbatim: item.title)
                                .fontWeight(page == item ? .semibold : .regular)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 10)
                        .padding(.vertical, 8)
                        .background(
                            page == item ? Color.accentColor.opacity(0.13) : Color.clear,
                            in: RoundedRectangle(cornerRadius: 7)
                        )
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(page == item ? .isSelected : [])
                }
                Spacer(minLength: 0)
            }
            .padding(12)
            .frame(width: 168)
            .background(.bar)
            Divider()
            Form {
                switch page {
                case .general: general
                case .translation: translation
                case .dictation: dictation
                case .permissions: permissions
                case .updates: updates
                }
            }
            .formStyle(.grouped)
            .toggleStyle(.switch)
            .controlSize(.small)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .id(page)
        }
        .frame(width: 644, height: 470)
        .localizedInterface()
    }

    private var general: some View {
        Group {
            Section {
                LabeledContent(localizedText("Appearance")) {
                    Picker(localizedText("Appearance"), selection: $appearance) {
                        Text(localizedText("Follow System")).tag(AppAppearance.system)
                        Text(localizedText("Light")).tag(AppAppearance.light)
                        Text(localizedText("Dark")).tag(AppAppearance.dark)
                    }
                    .labelsHidden().pickerStyle(.segmented).fixedSize()
                    .onChange(of: appearance) { _, choice in
                        choice.apply()
                    }
                }
                languagePicker(
                    "Interface Language", selection: info.interfaceCode, options: info.interfaceOptions,
                    action: "interfaceLanguage")
                if info.login == 2 {
                    LabeledContent(localizedText("Allow PP in Login Items")) {
                        Button(localizedText("Open Login Items…")) { send("login") }.disabled(info.busy)
                    }
                } else {
                    Toggle(
                        localizedText("Open at Login"),
                        isOn: Binding(get: { info.login == 1 }, set: { _ in send("login") })
                    ).disabled(info.busy)
                }
            }

            Section {
                shortcutRow("Translate Selected Text", value: info.shortcut, action: "selection")
                shortcutRow("Translate Clipboard", value: info.clipboardShortcut, action: "clipboard")
            } header: {
                Text(localizedText("Keyboard Shortcut"))
            }

            Section {
                Button(role: .destructive) {
                    navigation.confirmRemoval = true
                } label: {
                    Text(localizedText("Uninstall PP"))
                }
                .disabled(!info.canRemove)
                .confirmationDialog(
                    localizedText("Uninstall PP"), isPresented: $navigation.confirmRemoval,
                    titleVisibility: .visible
                ) {
                    Button(localizedText("Move to Trash and Clear Settings"), role: .destructive) {
                        send("remove")
                    }
                } message: {
                    Text(localizedText("PP will move the app to the Trash and clear its settings."))
                }
            }
        }
    }

    private func shortcutRow(_ title: String, value: String, action: String) -> some View {
        LabeledContent(localizedText(title)) {
            HStack {
                Button(value.isEmpty ? localizedText("Record Shortcut…") : value) {
                    send("shortcut:" + action)
                }
                .help(localizedText("Record Shortcut…"))
                if !value.isEmpty {
                    Button {
                        send("shortcut.clear:" + action)
                    } label: {
                        Label(localizedText("Clear shortcut"), systemImage: "xmark.circle.fill")
                            .labelStyle(.iconOnly)
                    }
                    .buttonStyle(.plain)
                    .foregroundStyle(.secondary)
                    .help(localizedText("Clear shortcut"))
                }
            }
        }
        .disabled(info.busy)
    }

    private var translation: some View {
        Group {
            Section {
                Picker(
                    localizedText("Target Language"),
                    selection: Binding(get: { info.target }, set: { send("target:" + $0) })
                ) {
                    Text(localizedText("Use Language Rules")).tag("")
                    ForEach(info.languages, id: \.code) { language in
                        Text(verbatim: language.name).tag(language.code)
                    }
                }.pickerStyle(.menu)
                Toggle(
                    localizedText("Use Previous Context in Long Texts"),
                    isOn: Binding(get: { info.useContext }, set: { _ in send("context") }))
            }

            if info.target.isEmpty {
                Section {
                    route("*", label: localizedText("Other languages"))
                    let sources = info.languages.filter { $0.code != "zh-TR" }
                    ForEach(sources.filter { info.routes[$0.code] != nil }, id: \.code) { language in
                        route(language.code, label: language.name)
                    }
                    let remaining = sources.filter { info.routes[$0.code] == nil }
                    if !remaining.isEmpty {
                        Menu {
                            ForEach(remaining, id: \.code) { language in
                                Button(language.name) {
                                    let fallback = info.routes["*"] ?? "zh"
                                    let target =
                                        language.code == fallback
                                        ? (fallback == "en" ? "zh" : "en") : fallback
                                    send("route:\(language.code):\(target)")
                                }
                            }
                        } label: {
                            Label(localizedText("Add source language"), systemImage: "plus")
                        }.fixedSize()
                    }
                } header: {
                    Text(localizedText("Translation Rules"))
                } footer: {
                    Text(
                        localizedText(
                            "Specific languages take priority. Chinese includes Simplified and Traditional."))
                }
            }
        }
    }

    private var dictation: some View {
        Group {
            Section {
                languagePicker(
                    "Dictation Language", selection: info.voice, options: info.voices, action: "voice"
                )
                .disabled(info.busy)
                Toggle(
                    localizedText("Translate Dictation"),
                    isOn: Binding(
                        get: { info.translateDictation }, set: { send($0 ? "translated:1" : "translated:0") })
                ).disabled(info.busy)
            } footer: {
                Text(
                    info.translateDictation
                        ? localizedText("Dictate and Translate to %@", info.dictationTarget)
                        : localizedText("Dictate Without Translating"))
            }

            Section {
                Button(
                    localizedText(info.mapping ? "Restore Microphone Key" : "Remap Microphone Key to F5…")
                ) {
                    send(info.mapping ? "restore" : "map")
                }.disabled(info.busy)
            } header: {
                Text(localizedText("Keyboard Shortcut"))
            }
        }
    }

    private var permissions: some View {
        Section {
            if !info.accessibility {
                Button(localizedText("Allow Accessibility Access…")) { send("access") }
            } else if info.connected {
                Label(localizedText("Look Up Enabled · F5 to Dictate"), systemImage: "checkmark.circle")
                    .foregroundStyle(.secondary)
            } else {
                Button(localizedText("Reconnect F5")) { send("connect") }
            }
            if info.audioAllowed {
                Label(
                    localizedText("Microphone & Speech Recognition Allowed"), systemImage: "checkmark.circle"
                )
                .foregroundStyle(.secondary)
            } else {
                Button(localizedText("Allow Microphone & Speech Recognition…")) { send("authorize") }
            }
        }
    }

    private var updates: some View {
        Section {
            HStack {
                Text(localizedText("Check automatically"))
                Spacer()
                if info.frequency != "manual" {
                    Picker(
                        localizedText("Frequency"),
                        selection: Binding(
                            get: { info.frequency }, set: { send("update.frequency:" + $0) })
                    ) {
                        Text(localizedText("Hourly")).tag("hourly")
                        Text(localizedText("Daily")).tag("daily")
                        Text(localizedText("Weekly")).tag("weekly")
                    }.labelsHidden().pickerStyle(.menu).fixedSize()
                }
                Toggle(
                    localizedText("Check automatically"),
                    isOn: Binding(
                        get: { info.frequency != "manual" },
                        set: { send($0 ? "update.frequency:daily" : "update.frequency:manual") })
                )
                .labelsHidden()
            }
            Toggle(
                localizedText("Download updates automatically"),
                isOn: Binding(
                    get: { info.automatic }, set: { _ in send("update.automatic") }))
        } footer: {
            Text(localizedText("PP always asks before installing and restarting."))
        }
    }

    private func languagePicker(
        _ title: String, selection: String, options: [PreferencesInfo.Language], action: String
    ) -> some View {
        Picker(
            localizedText(title),
            selection: Binding(get: { selection }, set: { send(action + ":" + $0) })
        ) {
            ForEach(options, id: \.code) { language in
                Text(verbatim: language.name).tag(language.code)
            }
        }.pickerStyle(.menu)
    }

    private func route(_ source: String, label: String) -> some View {
        HStack {
            Text(verbatim: label)
                .frame(maxWidth: .infinity, alignment: .leading)
            Image(systemName: "arrow.forward").foregroundStyle(.secondary).accessibilityHidden(true)
            Picker(
                localizedText("Target for %@", label),
                selection: Binding(
                    get: { info.routes[source] ?? "zh" },
                    set: { send("route:\(source):\($0)") })
            ) {
                ForEach(info.languages, id: \.code) { language in
                    Text(verbatim: language.name).tag(language.code)
                }
            }.labelsHidden().pickerStyle(.menu).frame(width: 164)
            Button {
                send("route:\(source):")
            } label: {
                Label(localizedText("Remove language"), systemImage: "minus.circle").labelStyle(.iconOnly)
            }.buttonStyle(.plain).foregroundStyle(.secondary).help(localizedText("Remove language"))
                .disabled(source == "*").opacity(source == "*" ? 0 : 1).accessibilityHidden(source == "*")
        }
    }
}
