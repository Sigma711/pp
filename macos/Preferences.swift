import AppKit
import SwiftUI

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

    func update(_ json: String, mode: String, send: @escaping (String) -> Void) {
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
        window?.title = T("Settings")
        if mode == "show" {
            NSApp.activate()
            window?.makeKeyAndOrderFront(nil)
        }
    }
}

private struct PreferencesView: View {
    let info: PreferencesInfo
    let send: (String) -> Void

    private var sources: [PreferencesInfo.Language] {
        info.languages.filter { $0.code != "zh-TR" }
    }

    var body: some View {
        Form {
            Section {
                route("*", label: T("Any language"))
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
                        Label(T("Add source language"), systemImage: "plus")
                    }.fixedSize()
                }
            } header: {
                Label(T("Translation Rules"), systemImage: "character.bubble")
            } footer: {
                Text(T("Specific languages take priority. Chinese includes Simplified and Traditional."))
            }

            Section {
                HStack {
                    Text(T("Translate Selected Text"))
                    Spacer()
                    Button(info.shortcut.isEmpty ? T("Record Shortcut…") : info.shortcut) { send("shortcut") }
                        .help(T("Record Shortcut…"))
                    if !info.shortcut.isEmpty {
                        Button {
                            send("shortcut.clear")
                        } label: {
                            Label(T("Clear shortcut"), systemImage: "xmark.circle.fill").labelStyle(.iconOnly)
                        }.buttonStyle(.plain).foregroundStyle(.secondary).help(T("Clear shortcut"))
                    }
                }.disabled(info.busy)
                if info.login == 2 {
                    LabeledContent(T("Allow PP in Login Items")) {
                        Button(T("Open Login Items…")) { send("login") }
                    }
                } else {
                    Toggle(
                        T("Open at Login"),
                        isOn: Binding(get: { info.login == 1 }, set: { _ in send("login") }))
                }
            } header: {
                Label(T("General"), systemImage: "gearshape")
            }

            Section {
                HStack {
                    Text(T("Check automatically"))
                    Spacer()
                    if info.frequency != "manual" {
                        Picker(
                            T("Frequency"),
                            selection: Binding(
                                get: { info.frequency }, set: { send("update.frequency:" + $0) })
                        ) {
                            Text(T("Hourly")).tag("hourly")
                            Text(T("Daily")).tag("daily")
                            Text(T("Weekly")).tag("weekly")
                        }.labelsHidden().pickerStyle(.menu).fixedSize()
                    }
                    Toggle(
                        T("Check automatically"),
                        isOn: Binding(
                            get: { info.frequency != "manual" },
                            set: { send($0 ? "update.frequency:daily" : "update.frequency:manual") })
                    )
                    .labelsHidden()
                }
                Toggle(
                    T("Download updates automatically"),
                    isOn: Binding(
                        get: { info.automatic }, set: { _ in send("update.automatic") }))
            } header: {
                Label(T("Updates"), systemImage: "arrow.down.circle")
            } footer: {
                Text(T("PP always asks before installing and restarting."))
            }
        }
        .formStyle(.grouped).toggleStyle(.switch).controlSize(.small)
        .safeAreaInset(edge: .bottom, spacing: 0) {
            VStack(spacing: 0) {
                Divider()
                HStack {
                    Spacer()
                    Menu(T("More Settings")) { entries(info.settings) }.fixedSize()
                }.padding(.horizontal, 20).padding(.vertical, 12)
            }.background(.bar)
        }
        .frame(width: 460, height: 552)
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
            Image(systemName: "arrow.right").foregroundStyle(.secondary)
            Picker(
                T("Target for %@", label),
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
                Label(T("Remove language"), systemImage: "minus.circle").labelStyle(.iconOnly)
            }.buttonStyle(.plain).foregroundStyle(.secondary).help(T("Remove language"))
                .disabled(source == "*").opacity(source == "*" ? 0 : 1).accessibilityHidden(source == "*")
        }
    }
}
