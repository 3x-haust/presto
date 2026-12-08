package dev.presto.autofill

import org.json.JSONObject
import java.io.File

data class IndexEntry(val item: String, val title: String, val user: String, val service: String)
data class IndexPasskey(val item: String, val title: String, val rpId: String, val user: String, val credentialId: String)

class IndexEntries(val passwords: List<IndexEntry>, val codes: List<IndexEntry>, val passkeys: List<IndexPasskey>)

class IdentityIndex(val vault: String?, private val entries: IndexEntries) {
    val passwords get() = entries.passwords
    val codes get() = entries.codes
    val passkeys get() = entries.passkeys

    fun passwordsFor(target: Target): List<IndexEntry> = passwords.filter { target.keys.contains(it.service) }
    fun codesFor(target: Target): List<IndexEntry> = codes.filter { target.keys.contains(it.service) }
    fun passkeysFor(rpId: String): List<IndexPasskey> = passkeys.filter { it.rpId == rpId.lowercase() }

    companion object {
        val EMPTY = IdentityIndex(null, IndexEntries(emptyList(), emptyList(), emptyList()))

        fun read(file: File): IdentityIndex {
            if (!file.exists()) return EMPTY
            return runCatching { parse(file.readText()) }.getOrDefault(EMPTY)
        }

        fun parse(text: String): IdentityIndex {
            val o = JSONObject(text)
            fun list(name: String): List<IndexEntry> {
                val a = o.optJSONArray(name) ?: return emptyList()
                return (0 until a.length()).map { i ->
                    val e = a.getJSONObject(i)
                    IndexEntry(e.getString("item"), e.optString("title"), e.optString("user"), e.getString("service"))
                }
            }
            val pk = o.optJSONArray("passkeys")
            val passkeys = if (pk == null) emptyList() else (0 until pk.length()).map { i ->
                val e = pk.getJSONObject(i)
                IndexPasskey(e.getString("item"), e.optString("title"), e.getString("rpId"), e.optString("user"), e.getString("credentialId"))
            }
            return IdentityIndex(o.optString("vault", null), IndexEntries(list("passwords"), list("codes"), passkeys))
        }
    }
}
