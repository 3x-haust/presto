import Foundation
import SwiftUI

enum AutofillRequest {
    case passwords(services: [String])
    case password(itemId: String, services: [String])
    case codes(services: [String])
    case code(itemId: String, services: [String])
    case passkeys(rpId: String, clientDataHash: Data, allowed: [Data], services: [String])
    case passkey(rpId: String, credentialId: Data, clientDataHash: Data)
    case passkeyCreate(rpId: String, userName: String, displayName: String, userHandle: Data, clientDataHash: Data, exclude: [Data])
    case configuration
}

@MainActor
protocol AutofillHost: AnyObject {
    func cancel(userCancelled: Bool)
    func complete(fill: FillPayload)
    func complete(code: String)
    func complete(assertion: PasskeyAssertion, rpId: String, clientDataHash: Data)
    func complete(registration: PasskeyRegistration, rpId: String, clientDataHash: Data)
    func configurationDone()
    func vaultChanged(_ session: Session)
}

@MainActor
final class AutofillModel: ObservableObject {
    enum Phase: Equatable {
        case locked
        case offerBiometric
        case picking
        case passkeyCreate
        case configured
        case failed(String)
    }

    @Published var phase: Phase = .locked
    @Published var busy = false
    @Published var error: String?
    @Published var query = "" { didSet { refresh() } }
    @Published var matching: [ItemSummary] = []
    @Published var others: [ItemSummary] = []
    @Published var passkeys: [PasskeyIdentity] = []
    @Published var saveTargets: [ItemSummary] = []
    @Published var saveTarget: String?
    @Published var linkCandidate: ItemSummary?

    let request: AutofillRequest
    let store: PrestoStore?
    weak var host: AutofillHost?
    private(set) var session: Session?
    @Published private var doc: VaultDocument?

    init(request: AutofillRequest, store: PrestoStore?, host: AutofillHost?) {
        self.request = request
        self.store = store
        self.host = host
    }

    var services: [Service] {
        let raw: [String]
        switch request {
        case .passwords(let s), .password(_, let s), .codes(let s), .code(_, let s), .passkeys(_, _, _, let s): raw = s
        case .passkey(let rp, _, _), .passkeyCreate(let rp, _, _, _, _, _): raw = [rp]
        case .configuration: raw = []
        }
        return raw.map { Service(web: $0, app: nil, verifiedWeb: []) }
    }

    var siteName: String {
        services.first.map { serviceName(service: $0) } ?? ""
    }

    var wantsCodes: Bool {
        if case .codes = request { return true }
        if case .code = request { return true }
        return false
    }

    var unlockSubtitle: String {
        switch request {
        case .passwords, .password: return L("unlock.forFill", siteName)
        case .codes, .code: return L("unlock.forCode", siteName)
        case .passkeys(let rp, _, _, _), .passkey(let rp, _, _): return L("unlock.forPasskey", rp)
        case .passkeyCreate(let rp, _, _, _, _, _): return L("unlock.forPasskeySave", rp)
        case .configuration: return L("unlock.forSettings")
        }
    }

    var vaultId: String? { doc?.vaultId() }

    var biometricReady: Bool {
        guard let store, let id = vaultId else { return false }
        return store.biometricEnabled(id) && !store.passwordCheckDue(id)
    }

    func start(autoBiometric: Bool = true) {
        guard let store else { phase = .failed(StoreError.noVault.localizedDescription); return }
        do {
            doc = try store.document()
        } catch {
            phase = .failed(message(error))
            return
        }
        if let id = vaultId, store.biometricEnabled(id) {
            if store.passwordCheckDue(id) {
                error = StoreError.passwordCheckDue(days: store.passwordCheckDays).localizedDescription
            } else if autoBiometric {
                unlockWithBiometrics()
            }
        }
    }

    func unlockWithBiometrics() {
        guard let store, let doc else { return }
        busy = true
        error = nil
        let reason = L("unlock.reason")
        Task.detached {
            let result = Result { try store.unlockWithBiometrics(doc: doc, reason: reason) }
            await MainActor.run {
                self.busy = false
                switch result {
                case .success(let s): self.unlocked(s, byPassword: false)
                case .failure(StoreError.cancelled): break
                case .failure(let e): self.error = self.message(e)
                }
            }
        }
    }

    func unlock(password: String) {
        guard let store, let doc, !password.isEmpty else { return }
        busy = true
        error = nil
        Task.detached {
            let result = Result { try store.unlock(password: password, doc: doc) }
            await MainActor.run {
                self.busy = false
                switch result {
                case .success(let s): self.unlocked(s, byPassword: true)
                case .failure(PrestoError.WrongSecret): self.error = L("unlock.wrong")
                case .failure(let e): self.error = self.message(e)
                }
            }
        }
    }

    func useSession(_ s: Session, byPassword: Bool = false) {
        unlocked(s, byPassword: byPassword)
    }

    private func unlocked(_ s: Session, byPassword: Bool) {
        session = s
        if byPassword, let store, let id = vaultId, store.canOfferBiometric(id) {
            phase = .offerBiometric
            return
        }
        proceed()
    }

    func answerBiometric(enable: Bool) {
        guard let store, let id = vaultId, let session else { return }
        if enable {
            do { try store.enableBiometric(session) } catch { self.error = message(error) }
        } else {
            store.declineBiometric(id)
        }
        proceed()
    }

    private func proceed() {
        guard let session else { return }
        switch request {
        case .password(let id, _):
            fill(id)
        case .code(let id, _):
            fillCode(id)
        case .passkey(let rp, let cred, let hash):
            assert(rp: rp, credentialId: cred, hash: hash)
        case .passkeyCreate(let rp, let user, _, _, _, _):
            let all = (try? session.loginsFor(service: Service(web: rp, app: nil, verifiedWeb: []))) ?? []
            saveTargets = all
            saveTarget = all.first(where: { $0.username == user || $0.username == nil })?.id
            phase = .passkeyCreate
        case .configuration:
            host?.vaultChanged(session)
            phase = .configured
        case .passwords, .codes, .passkeys:
            refresh()
            phase = .picking
        }
    }

    func refresh() {
        guard let session else { return }
        let all = (try? session.search(query: query)) ?? []
        var hits: [ItemSummary] = []
        for svc in services {
            let list = wantsCodes ? (try? session.codesFor(service: svc)) : (try? session.loginsFor(service: svc))
            for item in list ?? [] where !hits.contains(where: { $0.id == item.id }) {
                if query.isEmpty || all.contains(where: { $0.id == item.id }) { hits.append(item) }
            }
        }
        matching = hits
        others = all.filter { item in
            item.kind == "login" && !hits.contains(where: { $0.id == item.id })
                && (wantsCodes ? item.hasTotp : (item.hasPassword || item.username != nil))
        }
        if case .passkeys(let rp, _, let allowed, _) = request {
            passkeys = (try? session.passkeysFor(rpId: rp, caller: .system, allow: allowed)) ?? []
        }
    }

    func pick(_ item: ItemSummary) {
        if matching.contains(where: { $0.id == item.id }) {
            wantsCodes ? fillCode(item.id) : fill(item.id)
        } else {
            linkCandidate = item
        }
    }

    func confirmLink() {
        guard let item = linkCandidate, let session, let svc = services.first else { return }
        linkCandidate = nil
        do {
            try session.rememberSite(itemId: item.id, service: svc)
            try store?.save(session)
            host?.vaultChanged(session)
            wantsCodes ? fillCode(item.id) : fill(item.id)
        } catch {
            self.error = message(error)
        }
    }

    func code(for item: ItemSummary) -> OneTimeCode? {
        guard let session else { return nil }
        for svc in services {
            if let c = try? session.oneTimeCode(itemId: item.id, service: svc) { return c }
        }
        return nil
    }

    private func fill(_ id: String) {
        guard let session else { return }
        var last: Error = PrestoError.OtherSite(service: siteName)
        for svc in services {
            do {
                let payload = try session.fill(itemId: id, service: svc)
                host?.complete(fill: payload)
                return
            } catch {
                last = error
            }
        }
        self.error = message(last)
        if case .password = request { phase = .failed(message(last)) }
    }

    private func fillCode(_ id: String) {
        guard let session else { return }
        var last: Error = PrestoError.OtherSite(service: siteName)
        for svc in services {
            do {
                let c = try session.oneTimeCode(itemId: id, service: svc)
                host?.complete(code: c.code)
                return
            } catch {
                last = error
            }
        }
        self.error = message(last)
        if case .code = request { phase = .failed(message(last)) }
    }

    func pickPasskey(_ p: PasskeyIdentity) {
        guard case .passkeys(let rp, let hash, _, _) = request else { return }
        assert(rp: rp, credentialId: p.credentialId, hash: hash)
    }

    private func assert(rp: String, credentialId: Data, hash: Data) {
        guard let session else { return }
        do {
            let a = try session.passkeyAssert(request: PasskeyAssertRequest(
                rpId: rp, caller: .system, credentialId: credentialId, clientDataHash: hash, userVerified: true))
            host?.complete(assertion: a, rpId: rp, clientDataHash: hash)
        } catch {
            phase = .failed(message(error))
        }
    }

    func savePasskey() {
        guard let session, case .passkeyCreate(let rp, let user, let display, let handle, let hash, let exclude) = request else { return }
        do {
            let reg = try session.passkeyCreate(request: PasskeyCreateRequest(
                rpId: rp, caller: .system, userHandle: handle, userName: user, displayName: display,
                exclude: exclude, itemId: saveTarget))
            try store?.save(session)
            host?.vaultChanged(session)
            host?.complete(registration: reg, rpId: rp, clientDataHash: hash)
        } catch PrestoError.Exists(let title) {
            error = L("passkey.exists", title)
        } catch {
            self.error = message(error)
        }
    }

    func cancel() {
        session?.lock()
        host?.cancel(userCancelled: true)
    }

    func finishConfiguration() {
        session?.lock()
        host?.configurationDone()
    }

    func message(_ e: Error) -> String {
        switch e {
        case let s as StoreError: return s.localizedDescription
        case PrestoError.WrongSecret: return L("unlock.wrong")
        case PrestoError.OtherSite: return L("error.otherSite")
        case PrestoError.Insecure: return L("error.insecure")
        case PrestoError.KeyOutOfDate: return StoreError.biometricOutOfDate.localizedDescription
        case PrestoError.Exists(let title): return L("passkey.exists", title)
        default: return L("error.generic", String(describing: e))
        }
    }
}
