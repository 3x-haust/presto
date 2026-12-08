package dev.presto.device

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.PersistableBundle
import android.provider.Settings
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricManager.Authenticators.BIOMETRIC_STRONG
import androidx.biometric.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import dev.presto.autofill.AndroidKeyVault
import dev.presto.autofill.KeyVault
import java.io.File
import java.security.SecureRandom
import java.util.Base64
import java.util.Locale
import javax.crypto.Cipher
import org.json.JSONObject

@InvokeArg
class AccountArgs {
    lateinit var account: String
}

@InvokeArg
class SetArgs {
    lateinit var account: String
    lateinit var value: String
}

@InvokeArg
class AuthArgs {
    lateinit var reason: String
    var allowPassword: Boolean = false
}

@InvokeArg
class ClipArgs {
    lateinit var text: String
    var secret: Boolean = false
}

@InvokeArg
class VaultArgs {
    lateinit var vault: String
}

@InvokeArg
class DaysArgs {
    var days: Int = 30
}

private const val BIOMETRIC_PREFIX = "touch-id:"
private const val SECRET_PREFIX = "secret-key:"

private fun b64(bytes: ByteArray): String = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)
private fun unb64(text: String): ByteArray = Base64.getUrlDecoder().decode(text.trim().trimEnd('='))

@TauriPlugin
class DevicePlugin(private val activity: Activity) : Plugin(activity) {
    private val prefs = activity.getSharedPreferences("presto", Context.MODE_PRIVATE)
    private val keys: KeyVault = AndroidKeyVault()
    private val dir = File(activity.filesDir, "Presto")
    private var clipAt: Long? = null

    private val korean get() = Locale.getDefault().language == "ko"
    private fun text(ko: String, en: String) = if (korean) ko else en

    private fun prefKey(account: String): String = when {
        account.startsWith(SECRET_PREFIX) -> "secretKey:" + account.removePrefix(SECRET_PREFIX)
        else -> "store:$account"
    }

    private fun prompt(
        title: String,
        authenticators: Int,
        crypto: BiometricPrompt.CryptoObject?,
        done: (BiometricPrompt.AuthenticationResult?) -> Unit,
    ) {
        val host = activity as FragmentActivity
        host.runOnUiThread {
            val info = BiometricPrompt.PromptInfo.Builder()
                .setTitle(title)
                .setAllowedAuthenticators(authenticators)
                .apply { if (authenticators and DEVICE_CREDENTIAL == 0) setNegativeButtonText(text("취소", "Cancel")) }
                .build()
            val prompt = BiometricPrompt(host, ContextCompat.getMainExecutor(host), object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) = done(result)
                override fun onAuthenticationError(code: Int, message: CharSequence) = done(null)
            })
            if (crypto != null) prompt.authenticate(info, crypto) else prompt.authenticate(info)
        }
    }

    @Command
    fun paths(invoke: Invoke) {
        dir.mkdirs()
        val id = prefs.getString("deviceId", null) ?: b64(ByteArray(9).also { SecureRandom().nextBytes(it) }).also {
            prefs.edit().putString("deviceId", it).apply()
        }
        invoke.resolve(JSObject().apply {
            put("home", dir.path)
            put("deviceId", id)
            put("name", Build.MODEL)
        })
    }

    @Command
    fun secretGet(invoke: Invoke) {
        val account = invoke.parseArgs(AccountArgs::class.java).account
        if (!account.startsWith(BIOMETRIC_PREFIX)) {
            val sealed = prefs.getString(prefKey(account), null)
            val value = sealed?.let {
                try {
                    keys.open(KeyVault.SECRET_ALIAS, it)
                } catch (e: Exception) {
                    null
                }
            }
            invoke.resolve(JSObject().apply { put("value", value?.let { b64(it) } ?: JSONObject.NULL) })
            return
        }
        val vault = account.removePrefix(BIOMETRIC_PREFIX)
        val sealed = prefs.getString("biometricKey:$vault", null)
        if (sealed == null) {
            invoke.resolve(JSObject().apply { put("value", JSONObject.NULL) })
            return
        }
        val cipher: Cipher = try {
            keys.biometricCipherFor(KeyVault.biometricAlias(vault), sealed)
        } catch (e: KeyVault.KeyGone) {
            forgetBiometric(vault)
            invoke.resolve(JSObject().apply { put("value", JSONObject.NULL) })
            return
        }
        prompt(text("Presto 잠금 해제", "Unlock Presto"), BIOMETRIC_STRONG, BiometricPrompt.CryptoObject(cipher)) { result ->
            val c = result?.cryptoObject?.cipher
            if (c == null) {
                invoke.reject("cancelled")
            } else {
                try {
                    val raw = keys.openWith(c, sealed)
                    invoke.resolve(JSObject().apply { put("value", b64(raw)) })
                    raw.fill(0)
                } catch (e: Exception) {
                    forgetBiometric(vault)
                    invoke.resolve(JSObject().apply { put("value", JSONObject.NULL) })
                }
            }
        }
    }

    @Command
    fun secretSet(invoke: Invoke) {
        val args = invoke.parseArgs(SetArgs::class.java)
        val value = unb64(args.value)
        if (!args.account.startsWith(BIOMETRIC_PREFIX)) {
            prefs.edit().putString(prefKey(args.account), keys.seal(KeyVault.SECRET_ALIAS, value)).apply()
            value.fill(0)
            invoke.resolve()
            return
        }
        val vault = args.account.removePrefix(BIOMETRIC_PREFIX)
        val alias = KeyVault.biometricAlias(vault)
        keys.delete(alias)
        val cipher = keys.newBiometricCipher(alias)
        prompt(text("지문으로 잠금 해제 켜기", "Turn on fingerprint unlock"), BIOMETRIC_STRONG, BiometricPrompt.CryptoObject(cipher)) { result ->
            val c = result?.cryptoObject?.cipher
            if (c == null) {
                invoke.reject("cancelled")
            } else {
                prefs.edit().putString("biometricKey:$vault", keys.sealWith(c, value)).apply()
                invoke.resolve()
            }
            value.fill(0)
        }
    }

    @Command
    fun secretDelete(invoke: Invoke) {
        val account = invoke.parseArgs(AccountArgs::class.java).account
        if (account.startsWith(BIOMETRIC_PREFIX)) {
            forgetBiometric(account.removePrefix(BIOMETRIC_PREFIX))
        } else {
            prefs.edit().remove(prefKey(account)).apply()
        }
        invoke.resolve()
    }

    private fun forgetBiometric(vault: String) {
        prefs.edit().remove("biometricKey:$vault").apply()
        keys.delete(KeyVault.biometricAlias(vault))
    }

    @Command
    fun biometrics(invoke: Invoke) {
        val ok = BiometricManager.from(activity).canAuthenticate(BIOMETRIC_STRONG) == BiometricManager.BIOMETRIC_SUCCESS
        invoke.resolve(JSObject().apply { put("value", ok) })
    }

    @Command
    fun authenticate(invoke: Invoke) {
        val args = invoke.parseArgs(AuthArgs::class.java)
        val allowed = if (args.allowPassword && Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            BIOMETRIC_STRONG or DEVICE_CREDENTIAL
        } else {
            BIOMETRIC_STRONG
        }
        prompt(args.reason, allowed, null) { result ->
            invoke.resolve(JSObject().apply { put("value", result != null) })
        }
    }

    @Command
    fun clipboardSet(invoke: Invoke) {
        val args = invoke.parseArgs(ClipArgs::class.java)
        activity.runOnUiThread {
            val board = activity.getSystemService(ClipboardManager::class.java)
            val clip = ClipData.newPlainText("Presto", args.text)
            if (args.secret) {
                clip.description.extras = PersistableBundle().apply {
                    putBoolean("android.content.extra.IS_SENSITIVE", true)
                }
            }
            board.setPrimaryClip(clip)
            clipAt = board.primaryClipDescription?.timestamp
            invoke.resolve()
        }
    }

    @Command
    fun clipboardClear(invoke: Invoke) {
        activity.runOnUiThread {
            val board = activity.getSystemService(ClipboardManager::class.java)
            val now = board.primaryClipDescription
            if (clipAt != null && now != null && now.label == "Presto" && now.timestamp == clipAt) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) board.clearPrimaryClip()
            }
            clipAt = null
            invoke.resolve()
        }
    }

    @Command
    fun passwordUnlocked(invoke: Invoke) {
        val vault = invoke.parseArgs(VaultArgs::class.java).vault
        prefs.edit().putLong("lastPasswordUnlock:$vault", System.currentTimeMillis()).apply()
        invoke.resolve()
    }

    @Command
    fun verifyDays(invoke: Invoke) {
        prefs.edit().putInt("passwordCheckDays", invoke.parseArgs(DaysArgs::class.java).days).apply()
        invoke.resolve()
    }

    @Command
    fun vaultChanged(invoke: Invoke) {
        val index = invoke.getArgs().getJSONObject("index")
        val vault = index.getString("vault")
        if (!index.isNull("sharingKey")) {
            prefs.edit().putString("sharingKey:$vault", index.getString("sharingKey")).apply()
        }
        index.remove("sharingKey")
        dir.mkdirs()
        val tmp = File(dir, "identities.json.tmp")
        tmp.writeText(index.toString())
        tmp.renameTo(File(dir, "identities.json"))
        invoke.resolve()
    }

    @Command
    fun vaultRemoved(invoke: Invoke) {
        val vault = invoke.parseArgs(VaultArgs::class.java).vault
        forgetBiometric(vault)
        prefs.edit()
            .remove("biometricDeclined:$vault")
            .remove("lastPasswordUnlock:$vault")
            .remove("sharingKey:$vault")
            .apply()
        File(dir, "identities.json").delete()
        File(dir, "inbox").deleteRecursively()
        invoke.resolve()
    }

    @Command
    fun openAutofillSettings(invoke: Invoke) {
        val intent = Intent(Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE, Uri.parse("package:" + activity.packageName))
        try {
            activity.startActivity(intent)
        } catch (e: Exception) {
            activity.startActivity(Intent(Settings.ACTION_SETTINGS))
        }
        invoke.resolve()
    }
}
