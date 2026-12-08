import AuthenticationServices
import Foundation
import LocalAuthentication
import Security
import Tauri
import UIKit
import UniformTypeIdentifiers
import WebKit

private let appGroup = "group.dev.presto"
private let keychainService = "dev.presto"
private let biometricPrefix = "touch-id:"

struct AccountArgs: Decodable {
  let account: String
}

struct SetArgs: Decodable {
  let account: String
  let value: String
}

struct AuthArgs: Decodable {
  let reason: String
  let allowPassword: Bool
}

struct ClipArgs: Decodable {
  let text: String
  let secret: Bool
}

struct VaultArgs: Decodable {
  let vault: String
}

struct DaysArgs: Decodable {
  let days: Int
}

struct LoginIdentity: Decodable {
  let item: String
  let title: String
  let user: String
  let service: String
}

struct PasskeyIdentity: Decodable {
  let item: String
  let title: String
  let rpId: String
  let user: String
  let credentialId: String
  let userHandle: String
}

struct IdentityIndex: Decodable {
  let vault: String
  let passwords: [LoginIdentity]
  let codes: [LoginIdentity]
  let passkeys: [PasskeyIdentity]
}

struct IndexArgs: Decodable {
  let index: IdentityIndex
}

enum KeychainFailure: Error {
  case cancelled
  case status(OSStatus)
}

private func korean() -> Bool {
  Locale.preferredLanguages.first?.hasPrefix("ko") ?? false
}

private func text(_ ko: String, _ en: String) -> String {
  korean() ? ko : en
}

private func b64url(_ data: Data) -> String {
  data.base64EncodedString()
    .replacingOccurrences(of: "+", with: "-")
    .replacingOccurrences(of: "/", with: "_")
    .replacingOccurrences(of: "=", with: "")
}

private func unb64url(_ text: String) -> Data? {
  var s = text.replacingOccurrences(of: "-", with: "+").replacingOccurrences(of: "_", with: "/")
  while s.count % 4 != 0 { s += "=" }
  return Data(base64Encoded: s)
}

class DevicePlugin: Plugin {
  private let defaults = UserDefaults(suiteName: appGroup)
  private var pasteChange: Int?

  private func account(_ name: String) -> (String, Bool) {
    if name.hasPrefix(biometricPrefix) {
      return ("vault-key:" + name.dropFirst(biometricPrefix.count), true)
    }
    return (name, false)
  }

  private func query(_ account: String) -> [String: Any] {
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: keychainService,
      kSecAttrAccount as String: account,
    ]
  }

  private func evaluate(_ policy: LAPolicy, reason: String) -> (Bool, LAContext) {
    let context = LAContext()
    var error: NSError?
    guard context.canEvaluatePolicy(policy, error: &error) else { return (false, context) }
    let done = DispatchSemaphore(value: 0)
    var ok = false
    context.evaluatePolicy(policy, localizedReason: reason) { success, _ in
      ok = success
      done.signal()
    }
    done.wait()
    return (ok, context)
  }

  @objc public func paths(_ invoke: Invoke) throws {
    guard
      let container = FileManager.default.containerURL(
        forSecurityApplicationGroupIdentifier: appGroup),
      let defaults
    else {
      invoke.reject("the app group is not available")
      return
    }
    let home = container.appendingPathComponent("Presto", isDirectory: true)
    try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
    var id = defaults.string(forKey: "deviceId")
    if id == nil {
      var bytes = [UInt8](repeating: 0, count: 9)
      guard SecRandomCopyBytes(kSecRandomDefault, bytes.count, &bytes) == errSecSuccess else {
        invoke.reject("no random source")
        return
      }
      id = b64url(Data(bytes))
      defaults.set(id, forKey: "deviceId")
    }
    invoke.resolve(["home": home.path, "deviceId": id, "name": UIDevice.current.model])
  }

  @objc public func secretGet(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(AccountArgs.self)
    let (name, biometric) = account(args.account)
    var q = query(name)
    q[kSecReturnData as String] = true
    q[kSecMatchLimit as String] = kSecMatchLimitOne
    if biometric {
      let context = LAContext()
      context.localizedReason = text("Presto 잠금 해제", "Unlock Presto")
      q[kSecUseAuthenticationContext as String] = context
    }
    var out: CFTypeRef?
    let status = SecItemCopyMatching(q as CFDictionary, &out)
    switch status {
    case errSecSuccess:
      invoke.resolve(["value": (out as? Data).map(b64url)])
    case errSecItemNotFound:
      invoke.resolve(["value": nil])
    case errSecUserCanceled, errSecAuthFailed:
      invoke.reject("cancelled")
    default:
      invoke.reject("keychain error \(status)")
    }
  }

  @objc public func secretSet(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(SetArgs.self)
    guard let value = unb64url(args.value) else {
      invoke.reject("damaged value")
      return
    }
    let (name, biometric) = account(args.account)
    var q = query(name)
    q[kSecValueData as String] = value
    if biometric {
      let (ok, _) = evaluate(
        .deviceOwnerAuthenticationWithBiometrics,
        reason: text("Face ID로 잠금 해제 켜기", "Turn on Face ID unlock"))
      guard ok else {
        invoke.reject("cancelled")
        return
      }
      var error: Unmanaged<CFError>?
      guard
        let access = SecAccessControlCreateWithFlags(
          nil, kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly, .biometryCurrentSet, &error)
      else {
        invoke.reject("Face ID is not available")
        return
      }
      q[kSecAttrAccessControl as String] = access
    } else {
      q[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
    }
    SecItemDelete(query(name) as CFDictionary)
    let status = SecItemAdd(q as CFDictionary, nil)
    guard status == errSecSuccess else {
      invoke.reject("keychain error \(status)")
      return
    }
    if biometric {
      defaults?.set(true, forKey: "biometric:" + args.account.dropFirst(biometricPrefix.count))
    }
    invoke.resolve()
  }

  @objc public func secretDelete(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(AccountArgs.self)
    let (name, biometric) = account(args.account)
    SecItemDelete(query(name) as CFDictionary)
    if biometric {
      defaults?.removeObject(forKey: "biometric:" + args.account.dropFirst(biometricPrefix.count))
    }
    invoke.resolve()
  }

  @objc public func biometrics(_ invoke: Invoke) {
    let ok = LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
    invoke.resolve(["value": ok])
  }

  @objc public func authenticate(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(AuthArgs.self)
    let policy: LAPolicy =
      args.allowPassword ? .deviceOwnerAuthentication : .deviceOwnerAuthenticationWithBiometrics
    let (ok, _) = evaluate(policy, reason: args.reason)
    invoke.resolve(["value": ok])
  }

  @objc public func clipboardSet(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ClipArgs.self)
    DispatchQueue.main.sync {
      let board = UIPasteboard.general
      let item: [String: Any] = [UTType.utf8PlainText.identifier: args.text]
      if args.secret {
        board.setItems(
          [item],
          options: [.localOnly: true, .expirationDate: Date().addingTimeInterval(120)])
      } else {
        board.setItems([item], options: [:])
      }
      pasteChange = board.changeCount
    }
    invoke.resolve()
  }

  @objc public func clipboardClear(_ invoke: Invoke) {
    DispatchQueue.main.sync {
      let board = UIPasteboard.general
      if let change = pasteChange, board.changeCount == change {
        board.items = []
      }
      pasteChange = nil
    }
    invoke.resolve()
  }

  @objc public func passwordUnlocked(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(VaultArgs.self)
    defaults?.set(Date().timeIntervalSince1970, forKey: "lastPasswordUnlock:\(args.vault)")
    invoke.resolve()
  }

  @objc public func verifyDays(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(DaysArgs.self)
    defaults?.set(args.days, forKey: "passwordCheckDays")
    invoke.resolve()
  }

  @objc public func vaultChanged(_ invoke: Invoke) throws {
    let index = try invoke.parseArgs(IndexArgs.self).index
    var list: [ASCredentialIdentity] = []
    for p in index.passwords where !p.service.hasPrefix("androidapp://") {
      let svc = ASCredentialServiceIdentifier(identifier: p.service, type: .domain)
      list.append(
        ASPasswordCredentialIdentity(
          serviceIdentifier: svc, user: p.user, recordIdentifier: p.item))
    }
    for k in index.passkeys {
      guard let cred = unb64url(k.credentialId), let handle = unb64url(k.userHandle) else {
        continue
      }
      list.append(
        ASPasskeyCredentialIdentity(
          relyingPartyIdentifier: k.rpId, userName: k.user, credentialID: cred,
          userHandle: handle, recordIdentifier: k.item))
    }
    if #available(iOS 18.0, *) {
      for c in index.codes where !c.service.hasPrefix("androidapp://") {
        let svc = ASCredentialServiceIdentifier(identifier: c.service, type: .domain)
        list.append(
          ASOneTimeCodeCredentialIdentity(
            serviceIdentifier: svc, label: c.user.isEmpty ? c.title : c.user,
            recordIdentifier: c.item))
      }
    }
    Task {
      let store = ASCredentialIdentityStore.shared
      guard await store.state().isEnabled else { return }
      try? await store.replaceCredentialIdentities(list)
    }
    invoke.resolve()
  }

  @objc public func vaultRemoved(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(VaultArgs.self)
    SecItemDelete(query("vault-key:\(args.vault)") as CFDictionary)
    for key in ["biometric:", "biometricDeclined:", "lastPasswordUnlock:"] {
      defaults?.removeObject(forKey: key + args.vault)
    }
    Task {
      try? await ASCredentialIdentityStore.shared.removeAllCredentialIdentities()
    }
    invoke.resolve()
  }

  @objc public func openAutofillSettings(_ invoke: Invoke) {
    Task {
      if #available(iOS 18.0, *) {
        try? await ASSettingsHelper.openCredentialProviderAppSettings()
      } else {
        await MainActor.run {
          if let url = URL(string: UIApplication.openSettingsURLString) {
            UIApplication.shared.open(url)
          }
        }
      }
    }
    invoke.resolve()
  }
}

@_cdecl("init_plugin_presto_device")
func initPlugin() -> Plugin {
  return DevicePlugin()
}
