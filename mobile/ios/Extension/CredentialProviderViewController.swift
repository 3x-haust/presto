import AuthenticationServices
import SwiftUI

final class CredentialProviderViewController: ASCredentialProviderViewController, AutofillHost {
    private var model: AutofillModel?
    private var identityUpdate: Task<Void, Never>?

    private func show(_ request: AutofillRequest) {
        let m = AutofillModel(request: request, store: PrestoStore.shared(), host: self)
        model = m
        let hosting = UIHostingController(rootView: AutofillRoot(model: m))
        addChild(hosting)
        hosting.view.frame = view.bounds
        hosting.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(hosting.view)
        hosting.didMove(toParent: self)
        m.start()
    }

    override func prepareCredentialList(for serviceIdentifiers: [ASCredentialServiceIdentifier]) {
        show(.passwords(services: serviceIdentifiers.map(\.identifier)))
    }

    override func prepareCredentialList(
        for serviceIdentifiers: [ASCredentialServiceIdentifier],
        requestParameters: ASPasskeyCredentialRequestParameters
    ) {
        let rp = requestParameters.relyingPartyIdentifier
        let ids = serviceIdentifiers.map(\.identifier)
        show(.passkeys(rpId: rp, clientDataHash: requestParameters.clientDataHash,
                       allowed: requestParameters.allowedCredentials, services: ids.isEmpty ? [rp] : ids))
    }

    @available(iOS 18.0, *)
    override func prepareOneTimeCodeCredentialList(for serviceIdentifiers: [ASCredentialServiceIdentifier]) {
        show(.codes(services: serviceIdentifiers.map(\.identifier)))
    }

    override func provideCredentialWithoutUserInteraction(for credentialRequest: ASCredentialRequest) {
        extensionContext.cancelRequest(withError: NSError(
            domain: ASExtensionErrorDomain, code: ASExtensionError.userInteractionRequired.rawValue))
    }

    override func prepareInterfaceToProvideCredential(for credentialRequest: ASCredentialRequest) {
        if let r = credentialRequest as? ASPasskeyCredentialRequest,
           let ident = r.credentialIdentity as? ASPasskeyCredentialIdentity {
            show(.passkey(rpId: ident.relyingPartyIdentifier, credentialId: ident.credentialID, clientDataHash: r.clientDataHash))
            return
        }
        if #available(iOS 18.0, *), let ident = credentialRequest.credentialIdentity as? ASOneTimeCodeCredentialIdentity {
            show(.code(itemId: ident.recordIdentifier ?? "", services: [ident.serviceIdentifier.identifier]))
            return
        }
        if let ident = credentialRequest.credentialIdentity as? ASPasswordCredentialIdentity {
            show(.password(itemId: ident.recordIdentifier ?? "", services: [ident.serviceIdentifier.identifier]))
            return
        }
        cancel(userCancelled: false)
    }

    override func prepareInterface(forPasskeyRegistration registrationRequest: ASCredentialRequest) {
        guard let r = registrationRequest as? ASPasskeyCredentialRequest,
              let ident = r.credentialIdentity as? ASPasskeyCredentialIdentity,
              r.supportedAlgorithms.contains(ASCOSEAlgorithmIdentifier.ES256) else {
            cancel(userCancelled: false)
            return
        }
        var exclude: [Data] = []
        if #available(iOS 18.0, *) {
            exclude = r.excludedCredentials?.map(\.credentialID) ?? []
        }
        show(.passkeyCreate(rpId: ident.relyingPartyIdentifier, userName: ident.userName, displayName: ident.userName,
                            userHandle: ident.userHandle, clientDataHash: r.clientDataHash, exclude: exclude))
    }

    override func prepareInterfaceForExtensionConfiguration() {
        show(.configuration)
    }

    func cancel(userCancelled: Bool) {
        let code: ASExtensionError.Code = userCancelled ? .userCanceled : .failed
        extensionContext.cancelRequest(withError: NSError(domain: ASExtensionErrorDomain, code: code.rawValue))
    }

    func complete(fill: FillPayload) {
        model?.session?.lock()
        extensionContext.completeRequest(
            withSelectedCredential: ASPasswordCredential(user: fill.username, password: fill.password),
            completionHandler: nil)
    }

    func complete(code: String) {
        model?.session?.lock()
        if #available(iOS 18.0, *) {
            extensionContext.completeOneTimeCodeRequest(using: ASOneTimeCodeCredential(code: code), completionHandler: nil)
        }
    }

    func complete(assertion a: PasskeyAssertion, rpId: String, clientDataHash: Data) {
        model?.session?.lock()
        let credential = ASPasskeyAssertionCredential(
            userHandle: a.userHandle, relyingParty: rpId, signature: a.signature,
            clientDataHash: clientDataHash, authenticatorData: a.authenticatorData, credentialID: a.credentialId)
        extensionContext.completeAssertionRequest(using: credential, completionHandler: nil)
    }

    func complete(registration reg: PasskeyRegistration, rpId: String, clientDataHash: Data) {
        let pending = identityUpdate
        let credential = ASPasskeyRegistrationCredential(
            relyingParty: rpId, clientDataHash: clientDataHash,
            credentialID: reg.credentialId, attestationObject: reg.attestationObject)
        Task { @MainActor in
            await pending?.value
            self.model?.session?.lock()
            self.extensionContext.completeRegistrationRequest(using: credential, completionHandler: nil)
        }
    }

    func configurationDone() {
        let pending = identityUpdate
        Task { @MainActor in
            await pending?.value
            self.extensionContext.completeExtensionConfigurationRequest()
        }
    }

    func vaultChanged(_ session: Session) {
        guard let list = try? IdentitySync.identities(from: session) else { return }
        identityUpdate = Task { await IdentitySync.replace(list) }
    }
}
