package dev.presto.autofill

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import org.json.JSONObject
import java.security.MessageDigest

object Browsers {
    @Volatile private var cached: String? = null

    fun allowlist(context: Context): String = cached ?: context.resources.openRawResource(R.raw.privileged_browsers)
        .bufferedReader().use { it.readText() }.also { cached = it }

    fun isBrowser(context: Context, packageName: String): Boolean = packagesIn(allowlist(context)).contains(packageName)

    fun packagesIn(json: String): Set<String> {
        val apps = JSONObject(json).optJSONArray("apps") ?: return emptySet()
        return (0 until apps.length()).mapNotNull { apps.getJSONObject(it).optJSONObject("info")?.optString("package_name") }.toSet()
    }

    fun signingCertSha256(context: Context, packageName: String): List<String> {
        val pm = context.packageManager
        val sigs = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val info = pm.getPackageInfo(packageName, PackageManager.GET_SIGNING_CERTIFICATES)
            val s = info.signingInfo ?: return emptyList()
            if (s.hasMultipleSigners()) s.apkContentsSigners else s.signingCertificateHistory
        } else {
            @Suppress("DEPRECATION")
            pm.getPackageInfo(packageName, PackageManager.GET_SIGNATURES).signatures
        } ?: return emptyList()
        return sigs.map { sha256Hex(it.toByteArray()) }
    }

    fun sha256Hex(bytes: ByteArray): String =
        MessageDigest.getInstance("SHA-256").digest(bytes).joinToString(":") { "%02X".format(it) }
}
