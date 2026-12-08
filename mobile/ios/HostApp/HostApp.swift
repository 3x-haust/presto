import AuthenticationServices
import SwiftUI

@main
struct PrestoAutofillHostApp: App {
    var body: some Scene {
        WindowGroup {
            if let demo = Demo.fromArguments() {
                DemoScreen(demo: demo)
            } else {
                HomeView()
            }
        }
    }
}

struct HomeView: View {
    @State private var enabled: Bool?

    var body: some View {
        VStack(spacing: 16) {
            PrestoMark(size: 72)
            Text("Presto AutoFill").font(.title2.bold())
            Text("Test host for the AutoFill extension. Turn on Presto in Settings › General › AutoFill & Passwords.")
                .multilineTextAlignment(.center)
                .foregroundStyle(.secondary)
            if let enabled {
                Text(enabled ? "Extension is on" : "Extension is off").font(.footnote)
            }
        }
        .padding(32)
        .task { enabled = await ASCredentialIdentityStore.shared.state().isEnabled }
    }
}

struct Demo {
    let screen: String
    let request: AutofillRequest
    let store: PrestoStore
    let password: String?
    let biometric: Bool
    let width: CGFloat?
    let snapshot: String?
    let snapshotDelay: Double

    static func value(_ name: String) -> String? {
        let args = ProcessInfo.processInfo.arguments
        guard let i = args.firstIndex(of: "-presto-\(name)"), i + 1 < args.count else { return nil }
        return args[i + 1]
    }

    static func fromArguments() -> Demo? {
        guard let screen = value("demo"), let source = value("vault") else { return nil }
        let vault = NSTemporaryDirectory() + "demo-vault.presto"
        try? FileManager.default.removeItem(atPath: vault)
        try? FileManager.default.copyItem(atPath: source, toPath: vault)
        let site = value("service") ?? "naver.com"
        let rp = value("rp") ?? "github.com"
        let biometric = value("biometric") == "1"
        let defaults = UserDefaults(suiteName: "presto-demo")!
        defaults.removePersistentDomain(forName: "presto-demo")
        let secrets = MemoryStore()
        let store = PrestoStore(vaultURL: URL(fileURLWithPath: vault), defaults: defaults, secrets: secrets,
                                biometricsAvailable: { biometric })
        if let doc = try? store.document() {
            if let sk = value("secret") { try? store.keepSecretKey(sk, vault: doc.vaultId()) }
            if biometric {
                defaults.set(true, forKey: "biometric:\(doc.vaultId())")
                defaults.set(Date().timeIntervalSince1970, forKey: "lastPasswordUnlock:\(doc.vaultId())")
            }
        }
        let request: AutofillRequest
        switch screen {
        case "codes": request = .codes(services: [site])
        case "passkey-create":
            request = .passkeyCreate(rpId: rp, userName: value("user") ?? "octo", displayName: value("user") ?? "octo",
                                     userHandle: Data("demo-user".utf8), clientDataHash: Data(repeating: 1, count: 32), exclude: [])
        case "passkey-sign-in", "passkey-unlock":
            request = .passkeys(rpId: rp, clientDataHash: Data(repeating: 2, count: 32), allowed: [], services: [rp])
        case "configured": request = .configuration
        default: request = .passwords(services: [site])
        }
        return Demo(screen: screen, request: request, store: store, password: value("password"), biometric: biometric,
                    width: value("width").flatMap(Double.init).map { CGFloat($0) },
                    snapshot: value("snapshot"), snapshotDelay: value("snapshot-delay").flatMap(Double.init) ?? 3)
    }
}

@MainActor
final class DemoHost: ObservableObject, AutofillHost {
    @Published var result: String?

    func cancel(userCancelled: Bool) { result = "cancelled" }
    func complete(fill: FillPayload) { result = "filled \(fill.username) \(String(repeating: "•", count: fill.password.count))" }
    func complete(code: String) { result = "code \(code.count) digits" }
    func complete(assertion: PasskeyAssertion, rpId: String, clientDataHash: Data) {
        result = "signed in to \(rpId) as \(assertion.userName)"
    }
    func complete(registration: PasskeyRegistration, rpId: String, clientDataHash: Data) {
        result = "passkey saved to \(registration.title)"
    }
    func configurationDone() { result = "configured" }
    func vaultChanged(_ session: Session) {}
}

struct DemoScreen: View {
    let demo: Demo
    @StateObject private var host = DemoHost()
    @State private var model: AutofillModel?

    var body: some View {
        ZStack {
            Color.black.opacity(0.25).ignoresSafeArea()
            VStack(spacing: 0) {
                Spacer(minLength: 60)
                Group {
                    if let model {
                        AutofillRoot(model: model)
                    } else {
                        Theme.background
                    }
                }
                .clipShape(UnevenRoundedRectangle(topLeadingRadius: 22, topTrailingRadius: 22, style: .continuous))
                .ignoresSafeArea(edges: .bottom)
            }
            .frame(maxWidth: demo.width ?? .infinity)
            .frame(maxWidth: .infinity, alignment: .leading)

            if let result = host.result {
                Text(result)
                    .font(.footnote.monospaced())
                    .padding(10)
                    .background(.thinMaterial, in: Capsule())
                    .accessibilityIdentifier("result")
                    .frame(maxHeight: .infinity, alignment: .top)
                    .padding(.top, 12)
            }
        }
        .task {
            await start()
            if let path = demo.snapshot {
                try? await Task.sleep(for: .seconds(demo.snapshotDelay))
                snapshotWindow(to: path)
            }
        }
    }

    private func snapshotWindow(to path: String) {
        let windows = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.flatMap(\.windows)
        guard let window = windows.first(where: \.isKeyWindow) ?? windows.first else { return }
        let format = UIGraphicsImageRendererFormat()
        format.scale = 3
        let image = UIGraphicsImageRenderer(bounds: window.bounds, format: format).image { _ in
            window.drawHierarchy(in: window.bounds, afterScreenUpdates: true)
        }
        let crop = CGRect(x: 0, y: 0, width: min(demo.width ?? window.bounds.width, window.bounds.width) * 3,
                          height: window.bounds.height * 3)
        let cropped = image.cgImage?.cropping(to: crop).map { UIImage(cgImage: $0) } ?? image
        try? cropped.pngData()?.write(to: URL(fileURLWithPath: path), options: .atomic)
    }

    private func start() async {
        let m = AutofillModel(request: demo.request, store: demo.store, host: host)
        model = m
        if demo.screen == "unlock" || demo.screen == "passkey-unlock" {
            if demo.biometric, let password = demo.password, let doc = try? demo.store.document() {
                let store = demo.store
                await Task.detached {
                    if let s = try? store.unlock(password: password, doc: doc) {
                        try? store.enableBiometric(s)
                        s.lock()
                    }
                }.value
            }
            m.start(autoBiometric: false)
            return
        }
        guard let password = demo.password, let doc = try? demo.store.document() else {
            m.start()
            return
        }
        let store = demo.store
        let session = await Task.detached { try? store.unlock(password: password, doc: doc) }.value
        guard let session else { m.start(); return }
        if demo.screen == "passkey-sign-in", case .passkeys(let rp, _, _, _) = demo.request,
           (try? session.passkeysFor(rpId: rp, caller: .system, allow: []))?.isEmpty ?? true {
            _ = try? session.passkeyCreate(request: PasskeyCreateRequest(
                rpId: rp, caller: .system, userHandle: Data("demo-user".utf8), userName: "octo",
                displayName: "Octo", exclude: [], itemId: nil))
        }
        m.start()
        if demo.screen == "bio-offer" { demo.store.biometricsAvailable = { true } }
        m.useSession(session, byPassword: demo.screen == "bio-offer")
    }
}
