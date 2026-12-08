package dev.presto.autofill

import dev.presto.ffi.Service
import dev.presto.ffi.serviceKeys
import dev.presto.ffi.serviceName

data class Target(val web: String?, val app: String?, val verifiedWeb: List<String> = emptyList()) {
    val service: Service get() = Service(web, if (web == null) app else null, verifiedWeb)
    val keys: Set<String> by lazy { serviceKeys(service).toSet() }
    val label: String get() = serviceName(service).ifEmpty { app ?: web ?: "" }

    fun label(context: android.content.Context): String {
        val pkg = app
        if (web != null || pkg == null) return label
        return runCatching {
            val pm = context.packageManager
            pm.getApplicationLabel(pm.getApplicationInfo(pkg, 0)).toString()
        }.getOrNull()?.takeIf { it.isNotBlank() && it != pkg } ?: label
    }

    fun encode(): String = listOf(web ?: "", app ?: "", verifiedWeb.joinToString(",")).joinToString("\n")

    companion object {
        fun decode(text: String?): Target? {
            if (text.isNullOrEmpty()) return null
            val parts = text.split("\n")
            if (parts.size < 3) return null
            return Target(
                parts[0].ifEmpty { null },
                parts[1].ifEmpty { null },
                parts[2].split(",").filter { it.isNotEmpty() },
            )
        }
    }
}
