import AuthenticationServices
import CryptoKit
import XCTest
@testable import PrestoAutofillHost

final class PrestoKitTests: XCTestCase {
    struct Env {
        let vault: String
        let secret: String
        let password: String
    }

    static var cachedKey: Data?

    func env() throws -> Env {
        let e = ProcessInfo.processInfo.environment
        guard let vault = e["PRESTO_TEST_VAULT"], let secret = e["PRESTO_TEST_SECRET"], let password = e["PRESTO_TEST_PASSWORD"] else {
            throw XCTSkip("run mobile/ios/scripts/test.sh to make a test vault")
        }
        return Env(vault: vault, secret: secret, password: password)
    }

    func tempCopy(_ path: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("vault.presto")
        try FileManager.default.copyItem(at: URL(fileURLWithPath: path), to: url)
        return url
    }

    func session() throws -> Session {
        let e = try env()
        let doc = try VaultDocument.open(path: e.vault)
        if let key = Self.cachedKey { return try doc.unlockWithKey(key: key, deviceId: "ios-test") }
        let s = try doc.unlock(password: e.password, secretKey: e.secret, deviceId: "ios-test")
        Self.cachedKey = try s.vaultKey()
        return s
    }

    func web(_ w: String) -> Service { Service(web: w, app: nil, verifiedWeb: []) }

    func testUnlockListAndFill() throws {
        let s = try session()
        let all = try s.items()
        XCTAssertEqual(all.count, 9)
        let naver = try s.loginsFor(service: web("https://nid.naver.com/nidlogin.login"))
        XCTAssertEqual(naver.map(\.title), ["Naver"])
        let fill = try s.fill(itemId: naver[0].id, service: web("naver.com"))
        XCTAssertEqual(fill.username, "kim.presto")
        XCTAssertEqual(fill.password, "naver-pass-1")
        XCTAssertThrowsError(try s.fill(itemId: naver[0].id, service: web("naver.com.evil.test")))
        let gh = try s.codesFor(service: web("github.com"))
        XCTAssertEqual(gh.count, 1)
        XCTAssertEqual(try s.oneTimeCode(itemId: gh[0].id, service: web("github.com")).code.count, 6)
    }

    func testWrongPasswordAndStaleKey() throws {
        let e = try env()
        let doc = try VaultDocument.open(path: e.vault)
        XCTAssertThrowsError(try doc.unlock(password: "nope nope nope", secretKey: e.secret, deviceId: "x")) { err in
            guard case PrestoError.WrongSecret = err else { return XCTFail("\(err)") }
        }
        XCTAssertThrowsError(try doc.unlockWithKey(key: Data(repeating: 9, count: 32), deviceId: "x")) { err in
            guard case PrestoError.KeyOutOfDate = err else { return XCTFail("\(err)") }
        }
    }

    func testIdentitiesForTheSystemStore() throws {
        let s = try session()
        let list = try IdentitySync.identities(from: s)
        let passwords = list.compactMap { $0 as? ASPasswordCredentialIdentity }
        XCTAssertTrue(passwords.contains { $0.serviceIdentifier.identifier == "naver.com" && $0.user == "kim.presto" })
        XCTAssertFalse(passwords.contains { $0.serviceIdentifier.identifier.hasPrefix("androidapp") })
        if #available(iOS 18.0, *) {
            XCTAssertEqual(list.compactMap { $0 as? ASOneTimeCodeCredentialIdentity }.count, 1)
        }
    }

    func testPasskeyRegisterAndAssert() throws {
        let s = try session()
        let hash = Data(SHA256.hash(data: Data("{}".utf8)))
        let reg = try s.passkeyCreate(request: PasskeyCreateRequest(
            rpId: "github.com", caller: .system, userHandle: Data("u".utf8), userName: "octo",
            displayName: "Octo", exclude: [], itemId: nil))
        XCTAssertEqual(reg.title, "GitHub")
        let a = try s.passkeyAssert(request: PasskeyAssertRequest(
            rpId: "github.com", caller: .system, credentialId: reg.credentialId, clientDataHash: hash, userVerified: true))
        let key = try P256.Signing.PublicKey(derRepresentation: reg.publicKeySpki)
        let sig = try P256.Signing.ECDSASignature(derRepresentation: a.signature)
        XCTAssertTrue(key.isValidSignature(sig, for: a.authenticatorData + hash))
        XCTAssertThrowsError(try s.passkeysFor(rpId: "co.kr", caller: .system, allow: []))
    }

    func testSaveAndReopen() throws {
        let s = try session()
        let url = try tempCopy(try env().vault)
        let saved = try s.saveLogin(draft: LoginDraft(service: web("https://www.daum.net"), title: nil, username: "kim", password: "d1"))
        XCTAssertTrue(saved.created)
        _ = try s.saveTo(path: url.path)
        let again = try VaultDocument.open(path: url.path)
        XCTAssertEqual(again.itemCount(), 10)
    }

    func testStoreBiometricRules() throws {
        let e = try env()
        let defaults = UserDefaults(suiteName: "presto-tests")!
        defaults.removePersistentDomain(forName: "presto-tests")
        let store = PrestoStore(vaultURL: URL(fileURLWithPath: e.vault), defaults: defaults,
                                secrets: MemoryStore(), biometricsAvailable: { true })
        let doc = try store.document()
        let vault = doc.vaultId()
        XCTAssertThrowsError(try store.unlock(password: e.password, doc: doc))
        try store.keepSecretKey(e.secret, vault: vault)
        XCTAssertTrue(store.passwordCheckDue(vault))
        let s = try store.unlock(password: e.password, doc: doc)
        XCTAssertFalse(store.passwordCheckDue(vault))
        XCTAssertTrue(store.canOfferBiometric(vault))
        try store.enableBiometric(s)
        XCTAssertFalse(store.canOfferBiometric(vault))
        XCTAssertEqual(try store.unlockWithBiometrics(doc: doc, reason: "t").vaultId(), vault)
        XCTAssertTrue(store.passwordCheckDue(vault, now: Date().addingTimeInterval(31 * 86_400)))
        defaults.set(Date().addingTimeInterval(-31 * 86_400).timeIntervalSince1970, forKey: "lastPasswordUnlock:\(vault)")
        XCTAssertThrowsError(try store.unlockWithBiometrics(doc: doc, reason: "t")) { err in
            guard case StoreError.passwordCheckDue(30) = err else { return XCTFail("\(err)") }
        }
    }

    func testKeychainRoundTrip() throws {
        let k = KeychainStore()
        do {
            try k.set(Data("v".utf8), account: "presto-test", biometric: false)
        } catch StoreError.keychain(let status) where status == errSecMissingEntitlement {
            throw XCTSkip("simulator build has no keychain entitlement")
        }
        XCTAssertEqual(try k.get("presto-test", context: nil), Data("v".utf8))
        k.delete("presto-test")
        XCTAssertNil(try k.get("presto-test", context: nil))
    }
}
