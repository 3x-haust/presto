package dev.presto.autofill

import dev.presto.ffi.PasskeyAssertion
import dev.presto.ffi.PasskeyRegistration
import org.json.JSONArray
import org.json.JSONObject
import java.security.MessageDigest

object Passkeys {
    data class CreateOptions(
        val rpId: String,
        val challenge: String,
        val userId: ByteArray,
        val userName: String,
        val displayName: String,
        val exclude: List<ByteArray>,
        val es256: Boolean,
    )

    data class GetOptions(val rpId: String, val challenge: String, val allow: List<ByteArray>)

    fun parseCreate(json: String, fallbackRp: String?): CreateOptions {
        val o = JSONObject(json)
        val rp = o.optJSONObject("rp")
        val user = o.getJSONObject("user")
        val params = o.optJSONArray("pubKeyCredParams") ?: JSONArray()
        return CreateOptions(
            rpId = rp?.optString("id")?.ifEmpty { null } ?: fallbackRp ?: error("no rp id"),
            challenge = o.getString("challenge"),
            userId = unb64(user.getString("id")),
            userName = user.optString("name"),
            displayName = user.optString("displayName"),
            exclude = ids(o.optJSONArray("excludeCredentials")),
            es256 = (0 until params.length()).any { params.getJSONObject(it).optInt("alg") == -7 },
        )
    }

    fun parseGet(json: String, fallbackRp: String?): GetOptions {
        val o = JSONObject(json)
        return GetOptions(
            rpId = o.optString("rpId").ifEmpty { null } ?: fallbackRp ?: error("no rp id"),
            challenge = o.getString("challenge"),
            allow = ids(o.optJSONArray("allowCredentials")),
        )
    }

    private fun ids(a: JSONArray?): List<ByteArray> =
        if (a == null) emptyList() else (0 until a.length()).map { unb64(a.getJSONObject(it).getString("id")) }

    fun appOrigin(certSha256Hex: String): String {
        val raw = certSha256Hex.split(":").map { it.toInt(16).toByte() }.toByteArray()
        return "android:apk-key-hash:" + b64(raw)
    }

    fun clientDataJson(type: String, challenge: String, origin: String, packageName: String?): ByteArray {
        val o = JSONObject()
            .put("type", type)
            .put("challenge", challenge)
            .put("origin", origin)
            .put("crossOrigin", false)
        if (packageName != null) o.put("androidPackageName", packageName)
        return o.toString().replace("\\/", "/").toByteArray()
    }

    fun sha256(bytes: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256").digest(bytes)

    fun registrationJson(reg: PasskeyRegistration, clientData: ByteArray?): String {
        val id = b64(reg.credentialId)
        val response = JSONObject()
            .put("clientDataJSON", clientData?.let(::b64) ?: "")
            .put("attestationObject", b64(reg.attestationObject))
            .put("authenticatorData", b64(reg.authenticatorData))
            .put("transports", JSONArray(listOf("internal", "hybrid")))
            .put("publicKeyAlgorithm", reg.algorithm)
            .put("publicKey", b64(reg.publicKeySpki))
        return JSONObject()
            .put("id", id)
            .put("rawId", id)
            .put("type", "public-key")
            .put("authenticatorAttachment", "platform")
            .put("response", response)
            .put("clientExtensionResults", JSONObject().put("credProps", JSONObject().put("rk", true)))
            .toString()
    }

    fun assertionJson(a: PasskeyAssertion, clientData: ByteArray?): String {
        val id = b64(a.credentialId)
        val response = JSONObject()
            .put("clientDataJSON", clientData?.let(::b64) ?: "")
            .put("authenticatorData", b64(a.authenticatorData))
            .put("signature", b64(a.signature))
            .put("userHandle", b64(a.userHandle))
        return JSONObject()
            .put("id", id)
            .put("rawId", id)
            .put("type", "public-key")
            .put("authenticatorAttachment", "platform")
            .put("response", response)
            .put("clientExtensionResults", JSONObject())
            .toString()
    }
}
