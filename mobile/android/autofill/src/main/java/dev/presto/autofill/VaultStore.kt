package dev.presto.autofill

import android.content.Context
import android.content.SharedPreferences
import dev.presto.ffi.LoginDraft
import dev.presto.ffi.PrestoException
import dev.presto.ffi.Session
import dev.presto.ffi.VaultDocument
import dev.presto.ffi.newDeviceId
import dev.presto.ffi.sealedLogin
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID
import javax.crypto.Cipher

class StoreException(val kind: Kind, val days: Int = 0) : Exception(kind.name) {
    enum class Kind { NO_VAULT, NO_SECRET_KEY, BIOMETRIC_OFF, BIOMETRIC_OUT_OF_DATE, PASSWORD_CHECK_DUE }
}

class VaultStore(
    val dir: File,
    private val prefs: SharedPreferences,
    private val keys: KeyVault,
    private val clock: () -> Long = System::currentTimeMillis,
) {
    companion object {
        const val DEFAULT_PASSWORD_CHECK_DAYS = 30

        fun of(context: Context): VaultStore = VaultStore(
            File(context.filesDir, "Presto"),
            context.getSharedPreferences("presto", Context.MODE_PRIVATE),
            AndroidKeyVault(),
        )
    }

    val vaultFile get() = File(dir, "vault.presto")
    val identityFile get() = File(dir, "identities.json")
    val inboxDir get() = File(dir, "inbox")

    val deviceId: String
        get() = prefs.getString("deviceId", null) ?: newDeviceId().also { prefs.edit().putString("deviceId", it).apply() }

    var passwordCheckDays: Int
        get() = prefs.getInt("passwordCheckDays", DEFAULT_PASSWORD_CHECK_DAYS)
        set(v) { prefs.edit().putInt("passwordCheckDays", v).apply() }

    fun document(): VaultDocument {
        if (!vaultFile.exists()) throw StoreException(StoreException.Kind.NO_VAULT)
        return VaultDocument.open(vaultFile.path)
    }

    fun keepSecretKey(secret: String, vault: String) {
        val sealed = keys.seal(KeyVault.SECRET_ALIAS, secret.toByteArray())
        prefs.edit().putString("secretKey:$vault", sealed).apply()
    }

    fun hasSecretKey(vault: String) = prefs.contains("secretKey:$vault")

    fun unlock(password: String, doc: VaultDocument): Session {
        val vault = doc.vaultId()
        val sealed = prefs.getString("secretKey:$vault", null) ?: throw StoreException(StoreException.Kind.NO_SECRET_KEY)
        val raw = keys.open(KeyVault.SECRET_ALIAS, sealed)
        val secret = String(raw)
        raw.fill(0)
        val session = doc.unlock(password, secret, deviceId)
        prefs.edit().putLong("lastPasswordUnlock:$vault", clock()).apply()
        afterUnlock(session)
        return session
    }

    fun passwordCheckDue(vault: String): Boolean {
        val days = passwordCheckDays
        if (days <= 0) return false
        val last = prefs.getLong("lastPasswordUnlock:$vault", 0)
        return last == 0L || clock() - last > days * 86_400_000L
    }

    fun biometricEnabled(vault: String) = prefs.contains("biometricKey:$vault")
    fun biometricDeclined(vault: String) = prefs.getBoolean("biometricDeclined:$vault", false)
    fun declineBiometric(vault: String) = prefs.edit().putBoolean("biometricDeclined:$vault", true).apply()
    fun canOfferBiometric(vault: String, available: Boolean) = available && !biometricEnabled(vault) && !biometricDeclined(vault)

    fun biometricCipherToEnable(vault: String): Cipher = keys.newBiometricCipher(KeyVault.biometricAlias(vault))

    fun enableBiometric(session: Session, cipher: Cipher) {
        val vault = session.vaultId()
        val key = session.vaultKey()
        try {
            prefs.edit()
                .putString("biometricKey:$vault", keys.sealWith(cipher, key))
                .remove("biometricDeclined:$vault")
                .apply()
        } finally {
            key.fill(0)
        }
    }

    fun disableBiometric(vault: String) {
        prefs.edit().remove("biometricKey:$vault").apply()
        keys.delete(KeyVault.biometricAlias(vault))
    }

    fun biometricCipherToUnlock(vault: String): Cipher {
        if (!biometricEnabled(vault)) throw StoreException(StoreException.Kind.BIOMETRIC_OFF)
        if (passwordCheckDue(vault)) throw StoreException(StoreException.Kind.PASSWORD_CHECK_DUE, passwordCheckDays)
        val sealed = prefs.getString("biometricKey:$vault", null)!!
        return try {
            keys.biometricCipherFor(KeyVault.biometricAlias(vault), sealed)
        } catch (e: KeyVault.KeyGone) {
            disableBiometric(vault)
            throw StoreException(StoreException.Kind.BIOMETRIC_OUT_OF_DATE)
        }
    }

    fun unlockWithBiometric(doc: VaultDocument, cipher: Cipher): Session {
        val vault = doc.vaultId()
        val sealed = prefs.getString("biometricKey:$vault", null) ?: throw StoreException(StoreException.Kind.BIOMETRIC_OFF)
        val key = keys.openWith(cipher, sealed)
        try {
            val session = doc.unlockWithKey(key, deviceId)
            afterUnlock(session)
            return session
        } catch (e: PrestoException.KeyOutOfDate) {
            disableBiometric(vault)
            throw StoreException(StoreException.Kind.BIOMETRIC_OUT_OF_DATE)
        } finally {
            key.fill(0)
        }
    }

    private fun afterUnlock(session: Session) {
        prefs.edit().putString("sharingKey:${session.vaultId()}", session.sharingKey()).apply()
        if (acceptInbox(session) > 0) save(session)
        writeIdentities(session)
    }

    fun save(session: Session) {
        session.saveTo(vaultFile.path)
        writeIdentities(session)
    }

    fun writeIdentities(session: Session) {
        val ids = session.identities()
        val json = JSONObject()
        json.put("vault", session.vaultId())
        json.put("passwords", JSONArray(ids.passwords.map {
            JSONObject().put("item", it.itemId).put("title", it.title).put("user", it.user).put("service", it.service)
        }))
        json.put("codes", JSONArray(ids.oneTimeCodes.map {
            JSONObject().put("item", it.itemId).put("title", it.title).put("user", it.user).put("service", it.service)
        }))
        json.put("passkeys", JSONArray(ids.passkeys.map {
            JSONObject().put("item", it.itemId).put("title", it.title).put("rpId", it.rpId).put("user", it.userName)
                .put("credentialId", b64(it.credentialId))
        }))
        dir.mkdirs()
        val tmp = File(dir, "identities.json.tmp")
        tmp.writeText(json.toString())
        tmp.renameTo(identityFile)
    }

    fun identities(): IdentityIndex = IdentityIndex.read(identityFile)

    fun saveSealed(draft: LoginDraft): Boolean {
        val vault = runCatching { document().vaultId() }.getOrNull() ?: return false
        val key = prefs.getString("sharingKey:$vault", null) ?: return false
        val text = sealedLogin(key, draft)
        inboxDir.mkdirs()
        File(inboxDir, UUID.randomUUID().toString() + ".presto-share").writeText(text)
        return true
    }

    fun acceptInbox(session: Session): Int {
        var n = 0
        inboxDir.listFiles { f -> f.name.endsWith(".presto-share") }?.forEach { f ->
            if (runCatching { session.acceptSealed(f.readText()) }.isSuccess) {
                f.delete()
                n++
            }
        }
        return n
    }
}

fun b64(bytes: ByteArray): String = java.util.Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)
fun unb64(text: String): ByteArray = java.util.Base64.getUrlDecoder().decode(text.trim().trimEnd('='))
