# Presto AutoFill for iOS

The AutoFill credential provider extension (passwords, passkeys, one-time codes) and a tiny
host app that exists only to build and test it. The real app is Tauri's generated Xcode
project; this folder holds what to add to it.

```
Extension/   CredentialProviderViewController + Info.plist + entitlements
Shared/      code used by the extension and the app: vault store, Keychain, Face ID,
             identity store sync, SwiftUI sheets, en/ko strings
HostApp/     test host (launch arguments show each sheet with a throwaway vault)
Tests/       XCTest through the Rust bindings
UITests/     XCUITest of the sheets
Generated/   PrestoFFI.xcframework + PrestoFFI.swift (made by ffi/build-ios.sh, git-ignored)
```

## Build and test

```sh
ffi/build-ios.sh                     # Rust -> PrestoFFI.xcframework (device + simulator) + Swift bindings
cd mobile/ios && xcodegen generate   # project.yml -> PrestoAutofill.xcodeproj (git-ignored)
mobile/ios/scripts/test.sh --shots   # throwaway vault, headless simulator, unit + UI tests, screenshots
```

`scripts/test.sh` boots its own simulator with `xcrun simctl boot` (no Simulator window), and
deletes it at the end. DerivedData goes to `mobile/ios/build/`. `scripts/shots.sh` writes the
screenshots to `docs/shots/mobile/ios/`: the host app draws its own window to a PNG
(`-presto-snapshot <path>`), so the pictures do not depend on the simulator's screen layout.

## Adding it to the Tauri Xcode project

1. Run `ffi/build-ios.sh`. Add `Generated/PrestoFFI.xcframework` to the project (do not embed:
   it is a static library) and `Generated/PrestoFFI.swift` to the extension target.
2. File > New > Target > AutoFill Credential Provider Extension. Delete its template files and
   add `Extension/*` and `Shared/**` (including `Shared/Resources/*.lproj`) to it. Bundle id:
   `<app id>.credentials`. Deployment target 17.0. `APPLICATION_EXTENSION_API_ONLY = YES`.
3. Extension Info.plist: copy `NSExtension` from `Extension/Info.plist`
   (`ProvidesPasswords`, `ProvidesPasskeys`, `ProvidesOneTimeCodes`, `ShowsConfigurationUI`)
   and `NSFaceIDUsageDescription`.
4. Capabilities on both the app and the extension:
   - AutoFill Credential Provider
   - App Groups: `group.dev.presto`
   - Keychain Sharing: `dev.presto.shared` (Xcode writes `$(AppIdentifierPrefix)dev.presto.shared`)
5. Link `AuthenticationServices` and `LocalAuthentication`.

## What the main app must do

The extension reads only what the app leaves in the shared places:

| What | Where |
|---|---|
| Vault file | App Group container `Presto/vault.presto` (the app writes it; the extension merges and writes back with `Session.saveTo`, which locks the file) |
| Device id | `UserDefaults(suiteName: "group.dev.presto")["deviceId"]` (same id as the app, so both write as one device) |
| Secret key | Keychain, service `dev.presto`, account `secret-key:<vault id>`, `AfterFirstUnlockThisDeviceOnly` |
| Face ID key | Keychain, account `vault-key:<vault id>`, `.biometryCurrentSet`, `WhenPasscodeSetThisDeviceOnly`; flag `biometric:<vault id>` in the shared defaults |
| Last password unlock | shared defaults `lastPasswordUnlock:<vault id>` (seconds); Face ID is refused after `passwordCheckDays` (default 30) |
| QuickType suggestions | call `IdentitySync.update(from:)` after unlock, sync and every change; `IdentitySync.clear()` when the vault is removed |

`PrestoStore` in `Shared/PrestoStore.swift` implements all of this; the Tauri app can call it
from a small Swift plugin, or write the same values from Rust.

The identity store only ever gets titles, user names, domains and passkey ids, never secrets.

## Notes

- Password unlock inside the extension runs Argon2id with 64 MiB. iOS limits extension memory;
  this was only tested on the simulator. If a device kills the extension, keep Face ID as the
  extension's normal path and send password unlocks to the app.
- `provideCredentialWithoutUserInteraction` always asks for the sheet: the vault key is never
  kept outside the Face ID Keychain item.
- Passkeys are ES256 only; registration is refused if the site does not accept -7.
