package dev.presto.autofill

import android.content.Context
import dev.presto.ffi.Service
import dev.presto.ffi.assetLinksAllow
import dev.presto.ffi.assetLinksUrl
import dev.presto.ffi.serviceName
import java.net.HttpURLConnection
import java.net.URL

object AssetLinks {
    private const val TTL = 7L * 86_400_000L

    fun candidates(packageName: String): List<String> {
        val parts = packageName.lowercase().split('.').filter { it.isNotEmpty() }
        val out = LinkedHashSet<String>()
        for (n in 2..minOf(4, parts.size)) {
            val host = parts.take(n).reversed().joinToString(".")
            val site = serviceName(Service(host, null, emptyList()))
            if (site.contains('.') && site != host.substringAfter('.', "")) out.add(site)
        }
        return out.toList()
    }

    fun cachedDomains(context: Context, packageName: String): List<String> {
        val prefs = context.getSharedPreferences("presto-assetlinks", Context.MODE_PRIVATE)
        val at = prefs.getLong("at:$packageName", 0)
        if (System.currentTimeMillis() - at > TTL) return emptyList()
        return prefs.getString("ok:$packageName", "")!!.split(',').filter { it.isNotEmpty() }
    }

    fun verify(context: Context, packageName: String, domains: List<String> = candidates(packageName)): List<String> {
        val certs = runCatching { Browsers.signingCertSha256(context, packageName) }.getOrDefault(emptyList())
        if (certs.isEmpty()) return emptyList()
        val ok = domains.filter { d -> allows(d, packageName, certs) || allows("www.$d", packageName, certs) }
        context.getSharedPreferences("presto-assetlinks", Context.MODE_PRIVATE).edit()
            .putLong("at:$packageName", System.currentTimeMillis())
            .putString("ok:$packageName", ok.joinToString(","))
            .apply()
        return ok
    }

    fun allows(domain: String, packageName: String, certs: List<String>): Boolean {
        val url = assetLinksUrl(domain) ?: return false
        val body = runCatching { fetch(url) }.getOrNull() ?: return false
        return assetLinksAllow(body, packageName, certs)
    }

    private fun fetch(url: String): String? {
        val c = URL(url).openConnection() as HttpURLConnection
        c.connectTimeout = 3000
        c.readTimeout = 3000
        c.instanceFollowRedirects = false
        c.setRequestProperty("Accept", "application/json")
        return try {
            if (c.responseCode != 200) null else c.inputStream.bufferedReader().use { r ->
                val buf = CharArray(256 * 1024)
                val n = r.read(buf)
                if (n <= 0) null else String(buf, 0, n)
            }
        } finally {
            c.disconnect()
        }
    }
}
