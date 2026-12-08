import AuthenticationServices

enum IdentitySync {
    static func identities(from session: Session) throws -> [ASCredentialIdentity] {
        let all = try session.identities()
        var out: [ASCredentialIdentity] = []
        for p in all.passwords where !p.service.hasPrefix("androidapp://") {
            let svc = ASCredentialServiceIdentifier(identifier: p.service, type: .domain)
            out.append(ASPasswordCredentialIdentity(serviceIdentifier: svc, user: p.user, recordIdentifier: p.itemId))
        }
        for k in all.passkeys {
            out.append(ASPasskeyCredentialIdentity(
                relyingPartyIdentifier: k.rpId, userName: k.userName,
                credentialID: k.credentialId, userHandle: k.userHandle, recordIdentifier: k.itemId))
        }
        if #available(iOS 18.0, *) {
            for c in all.oneTimeCodes where !c.service.hasPrefix("androidapp://") {
                let svc = ASCredentialServiceIdentifier(identifier: c.service, type: .domain)
                out.append(ASOneTimeCodeCredentialIdentity(
                    serviceIdentifier: svc, label: c.user.isEmpty ? c.title : c.user, recordIdentifier: c.itemId))
            }
        }
        return out
    }

    static func update(from session: Session) async {
        guard let list = try? identities(from: session) else { return }
        await replace(list)
    }

    static func replace(_ list: [ASCredentialIdentity]) async {
        let store = ASCredentialIdentityStore.shared
        guard await store.state().isEnabled else { return }
        try? await store.replaceCredentialIdentities(list)
    }

    static func clear() async {
        try? await ASCredentialIdentityStore.shared.removeAllCredentialIdentities()
    }
}
