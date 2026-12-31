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
    struct Entry: Decodable {
        let title, action: String
        let enabled: Bool
        let state: Int
        let children: [Entry]
    }
    let settings: [Entry]
    let languages: [Language]
    let routes: [String: String]
    let frequency, shortcut: String
    let automatic, busy: Bool
    let login: Int
}

@MainActor final class Preferences {
    static let shared = Preferences()
    private var window: NSWindow?
    private var host: NSHostingController<PreferencesView>?

    func update(
        _ json: String, mode: String,
        present: @MainActor (NSWindow) -> Void = {
            NSApp.activate()
            $0.makeKeyAndOrderFront(nil)
        }, send: @escaping (String) -> Void
    ) {
        guard mode == "show" || window?.isVisible == true,
            let info = try? JSONDecoder().decode(PreferencesInfo.self, from: Data(json.utf8))
        else { return }
        let view = PreferencesView(info: info, send: send)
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

    @AppStorage(AppAppearance.key) private var appearance: AppAppearance = .system

    private var sources: [PreferencesInfo.Language] {
        info.languages.filter { $0.code != "zh-TR" }
    }

    var body: some View {
        Form {
            Section {
                route("*", label: localizedText("Any language"))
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
                                    language.code == fallback ? (fallback == "en" ? "zh" : "en") : fallback
                                send("route:\(language.code):\(target)")
                            }
                        }
                    } label: {
                        Label(localizedText("Add source language"), systemImage: "plus")
                    }.fixedSize()
                }
            } header: {
                Label(localizedText("Translation Rules"), systemImage: "character.bubble")
            } footer: {
                Text(
                    localizedText(
                        "Specific languages take priority. Chinese includes Simplified and Traditional."))
            }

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
                HStack {
                    Text(localizedText("Translate Selected Text"))
                    Spacer()
                    Button(info.shortcut.isEmpty ? localizedText("Record Shortcut…") : info.shortcut) {
                        send("shortcut")
                    }
                    .help(localizedText("Record Shortcut…"))
                    if !info.shortcut.isEmpty {
                        Button {
                            send("shortcut.clear")
                        } label: {
                            Label(localizedText("Clear shortcut"), systemImage: "xmark.circle.fill")
                                .labelStyle(.iconOnly)
                        }.buttonStyle(.plain).foregroundStyle(.secondary).help(
                            localizedText("Clear shortcut"))
                    }
                }.disabled(info.busy)
                if info.login == 2 {
                    LabeledContent(localizedText("Allow PP in Login Items")) {
                        Button(localizedText("Open Login Items…")) { send("login") }
                    }
                } else {
                    Toggle(
                        localizedText("Open at Login"),
                        isOn: Binding(get: { info.login == 1 }, set: { _ in send("login") }))
                }
            } header: {
                Label(localizedText("General"), systemImage: "gearshape")
            }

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
            } header: {
                Label(localizedText("Updates"), systemImage: "arrow.down.circle")
            } footer: {
                Text(localizedText("PP always asks before installing and restarting."))
            }
        }
        .formStyle(.grouped).toggleStyle(.switch).controlSize(.small)
        .safeAreaInset(edge: .bottom, spacing: 0) {
            VStack(spacing: 0) {
                Divider()
                HStack {
                    Spacer()
                    Menu(localizedText("More Settings")) { entries(info.settings) }.fixedSize()
                }.padding(.horizontal, 20).padding(.vertical, 12)
            }.background(.bar)
        }
        .frame(width: 460, height: 596)
        .localizedInterface()
    }

    private func entries(_ items: [PreferencesInfo.Entry]) -> AnyView {
        AnyView(
            ForEach(items.indices, id: \.self) { index in
                let item = items[index]
                if item.title.isEmpty {
                    Divider()
                } else if !item.children.isEmpty {
                    Menu(item.title) { entries(item.children) }.disabled(!item.enabled)
                } else {
                    Button {
                        send(item.action)
                    } label: {
                        if item.state == 1 {
                            Label(item.title, systemImage: "checkmark")
                        } else {
                            Text(verbatim: item.title)
                        }
                    }.disabled(!item.enabled)
                }
            })
    }

    private func route(_ source: String, label: String) -> some View {
        HStack {
            Text(verbatim: label).lineLimit(1).help(label)
                .frame(maxWidth: .infinity, alignment: .leading)
            Image(systemName: "arrow.forward").foregroundStyle(.secondary)
            Picker(
                localizedText("Target for %@", label),
                selection: Binding(
                    get: { info.routes[source] ?? "zh" },
                    set: { send("route:\(source):\($0)") })
            ) {
                ForEach(info.languages, id: \.code) { language in
                    Text(verbatim: language.name).tag(language.code)
                }
            }.labelsHidden().pickerStyle(.menu).frame(width: 170)
            Button {
                send("route:\(source):")
            } label: {
                Label(localizedText("Remove language"), systemImage: "minus.circle").labelStyle(.iconOnly)
            }.buttonStyle(.plain).foregroundStyle(.secondary).help(localizedText("Remove language"))
                .disabled(source == "*").opacity(source == "*" ? 0 : 1).accessibilityHidden(source == "*")
        }
    }
}
