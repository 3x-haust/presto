import Foundation
import LocalAuthentication
import Security

enum PrestoConfig {
    static let appGroup = "group.dev.presto"
    static let keychainService = "dev.presto"
    static let defaultPasswordCheckDays = 30
}

enum StoreError: LocalizedError {
    case noVault
    case noSecretKey
    case biometricOff
    case biometricOutOfDate
    case passwordCheckDue(days: Int)
    case cancelled
    case keychain(OSStatus)

    var errorDescription: String? {
        switch self {
        case .noVault: return L("error.noVault")
        case .noSecretKey: return L("error.noSecretKey")
        case .biometricOff: return L("error.biometricOff")
        case .biometricOutOfDate: return L("error.biometricOutOfDate")
        case .passwordCheckDue(let days): return String(format: L("error.passwordCheckDue"), days)
        case .cancelled: return L("error.cancelled")
        case .keychain(let s): return String(format: L("error.keychain"), Int(s))
        }
    }
}

protocol SecretStore {
    func get(_ account: String, context: LAContext?) throws -> Data?
    func set(_ data: Data, account: String, biometric: Bool) throws
    func delete(_ account: String)
}

struct KeychainStore: SecretStore {
    private func base(_ account: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: PrestoConfig.keychainService,
            kSecAttrAccount as String: account,
        ]
    }

    func get(_ account: String, context: LAContext?) throws -> Data? {
        var q = base(account)
        q[kSecReturnData as String] = true
        q[kSecMatchLimit as String] = kSecMatchLimitOne
        if let context { q[kSecUseAuthenticationContext as String] = context }
        var out: CFTypeRef?
        let status = SecItemCopyMatching(q as CFDictionary, &out)
        switch status {
        case errSecSuccess: return out as? Data
        case errSecItemNotFound: return nil
        case errSecUserCanceled, errSecAuthFailed: throw StoreError.cancelled
        default: throw StoreError.keychain(status)
        }
    }

    func set(_ data: Data, account: String, biometric: Bool) throws {
        delete(account)
        var q = base(account)
        q[kSecValueData as String] = data
        if biometric {
            var err: Unmanaged<CFError>?
            guard let access = SecAccessControlCreateWithFlags(
                nil, kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly, .biometryCurrentSet, &err
            ) else { throw StoreError.biometricOff }
            q[kSecAttrAccessControl as String] = access
        } else {
            q[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        }
        let status = SecItemAdd(q as CFDictionary, nil)
        guard status == errSecSuccess else { throw StoreError.keychain(status) }
    }

    func delete(_ account: String) {
        SecItemDelete(base(account) as CFDictionary)
    }
}

final class MemoryStore: SecretStore {
    private var values: [String: Data] = [:]
    func get(_ account: String, context: LAContext?) throws -> Data? { values[account] }
    func set(_ data: Data, account: String, biometric: Bool) throws { values[account] = data }
    func delete(_ account: String) { values[account] = nil }
}

final class PrestoStore {
    let vaultURL: URL
    let defaults: UserDefaults
    let secrets: SecretStore
    var biometricsAvailable: () -> Bool

    init(vaultURL: URL, defaults: UserDefaults, secrets: SecretStore, biometricsAvailable: @escaping () -> Bool) {
        self.vaultURL = vaultURL
        self.defaults = defaults
        self.secrets = secrets
        self.biometricsAvailable = biometricsAvailable
    }

    static func shared() -> PrestoStore? {
        guard let dir = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: PrestoConfig.appGroup),
              let defaults = UserDefaults(suiteName: PrestoConfig.appGroup) else { return nil }
        return PrestoStore(
            vaultURL: dir.appendingPathComponent("Presto/vault.presto"),
            defaults: defaults,
            secrets: KeychainStore(),
            biometricsAvailable: { LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil) }
        )
    }

    var deviceId: String {
        if let id = defaults.string(forKey: "deviceId") { return id }
        let id = newDeviceId()
        defaults.set(id, forKey: "deviceId")
        return id
    }

    func document() throws -> VaultDocument {
        guard FileManager.default.fileExists(atPath: vaultURL.path) else { throw StoreError.noVault }
        return try VaultDocument.open(path: vaultURL.path)
    }

    private func secretKeyAccount(_ vault: String) -> String { "secret-key:\(vault)" }
    private func vaultKeyAccount(_ vault: String) -> String { "vault-key:\(vault)" }

    func keepSecretKey(_ key: String, vault: String) throws {
        try secrets.set(Data(key.utf8), account: secretKeyAccount(vault), biometric: false)
    }

    var passwordCheckDays: Int {
        defaults.object(forKey: "passwordCheckDays") as? Int ?? PrestoConfig.defaultPasswordCheckDays
    }

    func biometricEnabled(_ vault: String) -> Bool {
        defaults.bool(forKey: "biometric:\(vault)")
    }

    func biometricDeclined(_ vault: String) -> Bool {
        defaults.bool(forKey: "biometricDeclined:\(vault)")
    }

    func declineBiometric(_ vault: String) {
        defaults.set(true, forKey: "biometricDeclined:\(vault)")
    }

    func passwordCheckDue(_ vault: String, now: Date = Date()) -> Bool {
        let days = passwordCheckDays
        guard days > 0 else { return false }
        let last = defaults.double(forKey: "lastPasswordUnlock:\(vault)")
        guard last > 0 else { return true }
        return now.timeIntervalSince1970 - last > Double(days) * 86_400
    }

    func unlock(password: String, doc: VaultDocument) throws -> Session {
        let vault = doc.vaultId()
        guard let raw = try secrets.get(secretKeyAccount(vault), context: nil),
              let sk = String(data: raw, encoding: .utf8) else { throw StoreError.noSecretKey }
        let session = try doc.unlock(password: password, secretKey: sk, deviceId: deviceId)
        defaults.set(Date().timeIntervalSince1970, forKey: "lastPasswordUnlock:\(vault)")
        return session
    }

    func canOfferBiometric(_ vault: String) -> Bool {
        biometricsAvailable() && !biometricEnabled(vault) && !biometricDeclined(vault)
    }

    func enableBiometric(_ session: Session) throws {
        let vault = try session.vaultId()
        var key = try session.vaultKey()
        defer { key.resetBytes(in: 0..<key.count) }
        try secrets.set(key, account: vaultKeyAccount(vault), biometric: true)
        defaults.set(true, forKey: "biometric:\(vault)")
        defaults.removeObject(forKey: "biometricDeclined:\(vault)")
    }

    func disableBiometric(_ vault: String) {
        secrets.delete(vaultKeyAccount(vault))
        defaults.set(false, forKey: "biometric:\(vault)")
    }

    func unlockWithBiometrics(doc: VaultDocument, reason: String) throws -> Session {
        let vault = doc.vaultId()
        guard biometricEnabled(vault) else { throw StoreError.biometricOff }
        if passwordCheckDue(vault) { throw StoreError.passwordCheckDue(days: passwordCheckDays) }
        let context = LAContext()
        context.localizedReason = reason
        context.localizedFallbackTitle = L("unlock.usePassword")
        guard var key = try secrets.get(vaultKeyAccount(vault), context: context) else {
            disableBiometric(vault)
            throw StoreError.biometricOutOfDate
        }
        defer { key.resetBytes(in: 0..<key.count) }
        do {
            return try doc.unlockWithKey(key: key, deviceId: deviceId)
        } catch PrestoError.KeyOutOfDate {
            disableBiometric(vault)
            throw StoreError.biometricOutOfDate
        }
    }

    func save(_ session: Session) throws {
        _ = try session.saveTo(path: vaultURL.path)
    }
}
