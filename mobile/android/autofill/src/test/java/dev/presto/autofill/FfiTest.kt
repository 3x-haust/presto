package dev.presto.autofill

import dev.presto.ffi.Caller
import dev.presto.ffi.LoginDraft
import dev.presto.ffi.PasskeyAssertRequest
import dev.presto.ffi.PasskeyCreateRequest
import dev.presto.ffi.PrestoException
import dev.presto.ffi.Session
import dev.presto.ffi.VaultDocument
import dev.presto.ffi.assetLinksAllow
import dev.presto.ffi.sealedLogin
import dev.presto.ffi.serviceKeys
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import java.io.File
import java.nio.file.Files

class FfiTest {
    private val vault = System.getenv("PRESTO_TEST_VAULT").orEmpty()

    private fun session(): Session {
        assumeTrue("run mobile/android/scripts or set PRESTO_TEST_VAULT", vault.isNotEmpty())
        return cached ?: VaultDocument.open(vault)
            .unlock(System.getenv("PRESTO_TEST_PASSWORD")!!, System.getenv("PRESTO_TEST_SECRET")!!, "android-test")
            .also { cached = it }
    }

    companion object {
        private var cached: Session? = null
    }

    @Test
    fun appAndWebTargets() {
        val s = session()
        val app = Target(null, "dev.presto.testapp")
        assertEquals(listOf("Presto Test App"), s.loginsFor(app.service).map { it.title })
        assertEquals(setOf("androidapp://dev.presto.testapp"), app.keys)
        val web = Target("https://nid.naver.com", "com.android.chrome")
        assertEquals("kim.presto", s.fill(s.loginsFor(web.service).single().id, web.service).username)
        val gh = Target(null, "com.github.android", listOf("github.com"))
        assertEquals(listOf("GitHub"), s.loginsFor(gh.service).map { it.title })
        assertTrue(s.loginsFor(Target(null, "com.github.android").service).isEmpty())
    }

    @Test
    fun wrongPasswordIsTyped() {
        assumeTrue(vault.isNotEmpty())
        try {
            VaultDocument.open(vault).unlock("not the password", System.getenv("PRESTO_TEST_SECRET")!!, "x")
            throw AssertionError("unlocked")
        } catch (e: PrestoException.WrongSecret) {
        }
    }

    @Test
    fun indexWrittenWithoutSecrets() {
        val s = session()
        val dir = Files.createTempDirectory("presto").toFile()
        val store = VaultStore(dir, FakePrefs(), FakeKeys())
        store.writeIdentities(s)
        val text = File(dir, "identities.json").readText()
        assertFalse(text.contains("naver-pass-1"))
        val idx = store.identities()
        assertEquals("tester", idx.passwordsFor(Target(null, "dev.presto.testapp")).single().user)
        assertEquals(1, idx.codesFor(Target("https://github.com", null)).size)
        dir.deleteRecursively()
    }

    @Test
    fun sealedSaveWhileLocked() {
        val s = session()
        val key = s.sharingKey()
        val draft = LoginDraft(Target(null, "com.example.shop").service, "Shop", "kim", "shop-pass")
        val sealed = sealedLogin(key, draft)
        assertFalse(sealed.contains("shop-pass"))
        val saved = s.acceptSealed(sealed)
        assertTrue(saved.created)
        assertEquals("shop-pass", s.fill(saved.itemId, Target(null, "com.example.shop").service).password)
    }

    @Test
    fun passkeyForAnAppWithAssetLinks() {
        val s = session()
        val caller = Caller.App("com.github.android", listOf("github.com"))
        val reg = s.passkeyCreate(PasskeyCreateRequest("github.com", caller, "u1".toByteArray(), "octo", "Octo", emptyList(), null))
        val clientData = Passkeys.clientDataJson("webauthn.get", "Y2g", "android:apk-key-hash:AA", "com.github.android")
        val a = s.passkeyAssert(PasskeyAssertRequest("github.com", caller, reg.credentialId, Passkeys.sha256(clientData), true))
        val json = org.json.JSONObject(Passkeys.assertionJson(a, clientData))
        assertEquals(b64(reg.credentialId), json.getString("id"))
        try {
            s.passkeyAssert(PasskeyAssertRequest("github.com", Caller.App("com.evil", emptyList()), reg.credentialId, ByteArray(32), true))
            throw AssertionError("allowed")
        } catch (e: PrestoException.RelyingParty) {
        }
        assertTrue(serviceKeys(Target(null, "com.github.android", listOf("github.com")).service).contains("github.com"))
        assertFalse(assetLinksAllow("[]", "a.b", listOf("AA")))
    }
}

class FakeKeys : KeyVault {
    override fun seal(alias: String, plain: ByteArray) = b64(plain)
    override fun open(alias: String, sealed: String) = unb64(sealed)
    override fun newBiometricCipher(alias: String) = throw UnsupportedOperationException()
    override fun biometricCipherFor(alias: String, sealed: String) = throw UnsupportedOperationException()
    override fun sealWith(cipher: javax.crypto.Cipher, plain: ByteArray) = throw UnsupportedOperationException()
    override fun openWith(cipher: javax.crypto.Cipher, sealed: String) = throw UnsupportedOperationException()
    override fun delete(alias: String) {}
}

class FakePrefs : android.content.SharedPreferences {
    private val m = HashMap<String, Any?>()
    override fun getAll(): MutableMap<String, *> = m
    override fun getString(k: String, d: String?) = m[k] as String? ?: d
    override fun getStringSet(k: String, d: MutableSet<String>?) = d
    override fun getInt(k: String, d: Int) = m[k] as Int? ?: d
    override fun getLong(k: String, d: Long) = m[k] as Long? ?: d
    override fun getFloat(k: String, d: Float) = d
    override fun getBoolean(k: String, d: Boolean) = m[k] as Boolean? ?: d
    override fun contains(k: String) = m.containsKey(k)
    override fun registerOnSharedPreferenceChangeListener(l: android.content.SharedPreferences.OnSharedPreferenceChangeListener?) {}
    override fun unregisterOnSharedPreferenceChangeListener(l: android.content.SharedPreferences.OnSharedPreferenceChangeListener?) {}
    override fun edit(): android.content.SharedPreferences.Editor = object : android.content.SharedPreferences.Editor {
        override fun putString(k: String, v: String?) = apply { m[k] = v }
        override fun putStringSet(k: String, v: MutableSet<String>?) = this
        override fun putInt(k: String, v: Int) = apply { m[k] = v }
        override fun putLong(k: String, v: Long) = apply { m[k] = v }
        override fun putFloat(k: String, v: Float) = this
        override fun putBoolean(k: String, v: Boolean) = apply { m[k] = v }
        override fun remove(k: String) = apply { m.remove(k) }
        override fun clear() = apply { m.clear() }
        override fun commit() = true
        override fun apply() {}
    }
}
