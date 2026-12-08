package dev.presto.autofill

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PasskeysTest {
    @Test
    fun parsesCreateAndGetOptions() {
        val create = """{"rp":{"id":"github.com","name":"GitHub"},"user":{"id":"dTE","name":"octo","displayName":"Octo"},
            "challenge":"Y2g","pubKeyCredParams":[{"type":"public-key","alg":-8},{"type":"public-key","alg":-7}],
            "excludeCredentials":[{"type":"public-key","id":"AQI"}]}"""
        val c = Passkeys.parseCreate(create, null)
        assertEquals("github.com", c.rpId)
        assertEquals("u1", String(c.userId))
        assertTrue(c.es256)
        assertEquals(listOf(1, 2), c.exclude.single().map { it.toInt() })
        val g = Passkeys.parseGet("""{"challenge":"Y2g","allowCredentials":[]}""", "example.com")
        assertEquals("example.com", g.rpId)
        assertTrue(g.allow.isEmpty())
        assertFalse(Passkeys.parseCreate(create.replace("-7", "-257"), null).es256)
    }

    @Test
    fun clientDataForApps() {
        val origin = Passkeys.appOrigin("14:6D:E9:83:C5:73:06:50:D8:EE:B9:95:2F:34:FC:64:16:A0:83:42:E6:1D:BE:A8:8A:04:96:B2:3F:CF:44:E5")
        assertTrue(origin.startsWith("android:apk-key-hash:"))
        val json = JSONObject(String(Passkeys.clientDataJson("webauthn.get", "Y2g", origin, "com.example")))
        assertEquals("webauthn.get", json.getString("type"))
        assertEquals("Y2g", json.getString("challenge"))
        assertEquals(origin, json.getString("origin"))
        assertEquals("com.example", json.getString("androidPackageName"))
        assertEquals(32, Passkeys.sha256(byteArrayOf(1)).size)
    }

    @Test
    fun indexRoundTrip() {
        val idx = IdentityIndex.parse("""{"vault":"v","passwords":[{"item":"a","title":"Naver","user":"kim","service":"naver.com"}],
            "codes":[],"passkeys":[{"item":"b","title":"GitHub","rpId":"github.com","user":"octo","credentialId":"AQI"}]}""")
        assertEquals("v", idx.vault)
        assertEquals("a", idx.passwordsFor(Target("https://nid.naver.com", null)).single().item)
        assertTrue(idx.passwordsFor(Target("https://naver.com.evil.test", null)).isEmpty())
        assertEquals("b", idx.passkeysFor("GitHub.com").single().item)
    }
}
