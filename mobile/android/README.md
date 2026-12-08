# Presto Autofill for Android

A Gradle library (`:autofill`) with everything Android needs outside the Tauri app:

- `PrestoAutofillService`: the Android autofill service. It reads the screen (web domain,
  package, autofill hints, HTML attributes, input types, labels such as 아이디 / 비밀번호 /
  인증번호), offers inline suggestions above the keyboard or a dropdown, saves new or
  changed logins, and fills one-time codes.
- `PrestoCredentialService`: a Credential Manager provider (Android 14+) for passwords and
  passkeys.
- `AuthActivity` / `CredentialActivity`: the bottom sheets for unlocking (fingerprint or
  password), picking an item, and saving a passkey.
- `VaultStore`, `KeyVault`, `IdentityIndex`, `SessionHolder`: vault file, Keystore keys,
  the secret-free index used for suggestions while locked, and the 5-minute unlocked session.
- `FormParser`, `AssetLinks`, `Browsers`, `Passkeys`: form parsing, Digital Asset Links,
  the privileged-browser allowlist, and WebAuthn JSON.

`:testapp` is a small app (a Korean login form plus setup and demo screens) used only for
testing and screenshots.

## Build and test

```sh
ffi/build-android.sh --host    # Rust -> jniLibs (arm64-v8a, x86_64) + Kotlin bindings + macOS dylib for JVM tests
cd mobile/android
mobile/scripts/make-test-vault.sh /tmp/presto-vault   # prints PRESTO_TEST_VAULT / _SECRET / _PASSWORD
PRESTO_TEST_VAULT=... PRESTO_TEST_SECRET=... PRESTO_TEST_PASSWORD=... ./gradlew :autofill:testDebugUnitTest
./gradlew :testapp:assembleDebug
```

The JVM tests use the real Rust library through JNA (the host dylib), so they cover parsing,
matching, the index, sealed saves and passkeys end to end. Tests that need a vault are skipped
when `PRESTO_TEST_VAULT` is not set.

On an emulator (`emulator -avd <name> -no-window -no-audio`):

```sh
adb install -r testapp/build/outputs/apk/debug/testapp-debug.apk
adb push $PRESTO_TEST_VAULT /sdcard/Android/data/dev.presto.testapp/files/vault.presto
adb shell am start -n dev.presto.testapp/.SetupActivity --es secret $PRESTO_TEST_SECRET --es password $PRESTO_TEST_PASSWORD
adb shell settings put secure autofill_service dev.presto.testapp/dev.presto.autofill.PrestoAutofillService
adb shell am start -n dev.presto.testapp/.LoginActivity    # tap 아이디: suggestions appear
```

`scripts/shots.sh <en|ko> <light|dark>` then takes the screenshots in `docs/shots/mobile/android/`
(coordinates assume a 1080x2400 screen such as the Pixel 7 profile).

`DemoActivity` opens a sheet directly: `--es screen unlock|codes|passkey|bio` (with
`--es web https://…` for the site).

## Adding it to the Tauri Android project

1. Copy or include this folder as a module of Tauri's generated Gradle project
   (`src-tauri/gen/android`): `include(":autofill")` with `projectDir` pointing here, and
   `implementation(project(":autofill"))` in the app module.
2. The library's manifest is merged into the app: the autofill service, the credential provider
   service, both activities, and the `INTERNET` / `USE_BIOMETRIC` permissions. Nothing else to
   declare.
3. The app writes the vault and keys where the library reads them (all in the app's own
   private storage, so no sharing setup is needed):

| What | Where |
|---|---|
| Vault file | `filesDir/Presto/vault.presto` (the library merges and writes back with `Session.saveTo`, which locks the file) |
| Secret key | `VaultStore.keepSecretKey(secret, vaultId)`: sealed with a Keystore AES key, kept in prefs `presto` |
| Device id | prefs `presto` / `deviceId` (`VaultStore.deviceId`), same id as the app |
| Fingerprint unlock | `VaultStore.enableBiometric(session, cipher)`: the vault key sealed with a Keystore key that needs strong biometrics and is dropped when fingerprints change |
| Suggestions while locked | `VaultStore.writeIdentities(session)` after unlock, sync and every change: `filesDir/Presto/identities.json` (titles, user names, sites, passkey ids; never secrets) |
| Saves while locked | sealed to the vault's sharing key into `filesDir/Presto/inbox/`; `VaultStore.acceptInbox(session)` after the next unlock |

4. To be offered in Settings > Passwords, the user picks Presto as the autofill service (and, on
   Android 14+, as a credential provider). The app can open
   `Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE` with `package:<app id>`.

## Security notes

- A web domain reported by an app is trusted only when the app is a known browser (the
  `privileged_browsers.json` allowlist from Google) or when the site's
  `/.well-known/assetlinks.json` names the app and its signing certificate. Other apps get
  logins saved for their own `androidapp://<package>` only.
- Passkeys for apps need the same asset links check; browsers pass the page origin.
- Only ES256 passkeys are created.

## Not checked here

Checked on an Android 16 emulator: inline suggestions, dropdown, unlock, picker, one-time codes,
the passkey and fingerprint sheets (demo screens), and a Credential Manager password sign-in from
the test app. Not checked: real devices, fingerprint unlock (the emulator had no enrolled
fingerprint), Credential Manager passkeys end to end, and passkeys in a real browser.
