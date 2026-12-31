import AppKit
import SwiftUI

private struct UpdateInfo: Decodable {
    let version, phase, status, notesVersion, notes: String
    let canInstall, error: Bool
    let percent: Int
    let last: TimeInterval
}

@MainActor final class About {
    static let shared = About()
    private var window: NSWindow?
    private var host: NSHostingController<AboutView>?

    func update(_ json: String, mode: String, send: @escaping (String) -> Void) {
        guard mode == "show" || window?.isVisible == true,
            let info = try? JSONDecoder().decode(UpdateInfo.self, from: Data(json.utf8))
        else { return }
        let view = AboutView(info: info, send: send, later: { [weak self] in self?.window?.close() })
        if let host {
            host.rootView = view
        } else {
            let controller = NSHostingController(rootView: view)
            controller.sizingOptions = [.preferredContentSize, .intrinsicContentSize]
            host = controller
            let panel = NSWindow(contentViewController: controller)
            panel.styleMask = [.titled, .closable]
            panel.isReleasedWhenClosed = false
            panel.center()
            window = panel
        }
        window?.title = T("About PP")
        if mode == "show" {
            NSApp.activate()
            window?.makeKeyAndOrderFront(nil)
        }
    }
}

private struct AboutView: View {
    let info: UpdateInfo
    let send: (String) -> Void
    let later: () -> Void

    var body: some View {
        VStack(spacing: 16) {
            HStack(spacing: 14) {
                Image(nsImage: NSApp.applicationIconImage)
                    .resizable().frame(width: 76, height: 76)
                    .accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 4) {
                    Text("PP").font(.largeTitle.bold())
                    Text(T("Version %@", info.version)).foregroundStyle(.secondary)
                }
                Spacer()
                VStack(alignment: .trailing, spacing: 6) {
                    Link(T("Website"), destination: URL(string: "https://github.com/Sigma711/pp")!)
                    Link(T("MIT License"), destination: URL(string: "https://github.com/Sigma711/pp/blob/main/LICENSE")!)
                }
            }
            GroupBox {
                VStack(alignment: .leading, spacing: 12) {
                    HStack(spacing: 8) {
                        if ["checking", "installing"].contains(info.phase) {
                            ProgressView().controlSize(.small)
                        } else {
                            Image(systemName: info.error ? "exclamationmark.triangle" : "arrow.down.circle")
                                .foregroundStyle(info.error ? Color.orange : Color.accentColor)
                        }
                        Text(status).font(.headline).fixedSize(horizontal: false, vertical: true)
                        Spacer(minLength: 0)
                    }
                    if info.phase == "fetching" {
                        ProgressView(value: Double(info.percent), total: 100)
                    }
                    if info.phase == "ready" && !info.canInstall {
                        Text(T("Finish dictation or save uninserted text before installing."))
                            .foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                    }
                    HStack {
                        Spacer()
                        actions
                    }
                    Divider()
                    DisclosureGroup(T("Release notes · %@", info.notesVersion)) {
                        ScrollView {
                            Text(notes).textSelection(.enabled)
                                .frame(maxWidth: .infinity, alignment: .leading).lineSpacing(2)
                                .padding(.vertical, 6).padding(.trailing, 12)
                        }.frame(height: 170)
                    }
                }.padding(10)
            }
            HStack {
                Spacer()
                Button { send("preferences") } label: {
                    Label(T("Settings"), systemImage: "gearshape")
                }.disabled(info.phase == "installing")
            }
        }.padding(22).frame(width: 456).fixedSize(horizontal: true, vertical: true)
    }

    @ViewBuilder private var actions: some View {
        switch info.phase {
        case "ready":
            Button { send("update.discard") } label: {
                Label(T("Discard Download"), systemImage: "trash").labelStyle(.iconOnly)
            }.help(T("Discard Download"))
            Spacer()
            Button(T("Later"), action: later).keyboardShortcut(.cancelAction)
            Button(T("Install %@ and Restart", info.notesVersion)) { send("update.install") }
                .buttonStyle(.borderedProminent).disabled(!info.canInstall)
        case "fetching":
            Button(T("Cancel Download")) { send("update.cancel") }
        case "available":
            Button { send("update.check") } label: {
                Label(T("Check for Updates…"), systemImage: "arrow.clockwise").labelStyle(.iconOnly)
            }.help(T("Check for Updates…"))
            Button(T("Download PP %@", info.notesVersion)) { send("update.download") }
                .buttonStyle(.borderedProminent)
        case "idle", "unchecked":
            Button(T("Check for Updates…")) { send("update.check") }
                .buttonStyle(.borderedProminent)
        default:
            EmptyView()
        }
    }

    private var status: String {
        guard info.phase == "unchecked", info.last > 0 else { return info.status }
        let date = Date(timeIntervalSince1970: info.last)
        return T("Last check · %@", date.formatted(.dateTime.month().day().hour().minute().locale(I18n.locale)))
    }

    private var notes: AttributedString {
        guard !info.notes.isEmpty else { return AttributedString(T("No release notes available.")) }
        let text = info.notes.replacingOccurrences(of: #"(?m)^#{1,6} (.+)$"#, with: "**$1**",
            options: .regularExpression)
            .replacingOccurrences(of: #"(?m)^- "#, with: "• ", options: .regularExpression)
        var result = (try? AttributedString(markdown: text,
            options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(text)
        // Release metadata is untrusted. Only the fixed project links above are actionable.
        result.link = nil
        return result
    }
}
