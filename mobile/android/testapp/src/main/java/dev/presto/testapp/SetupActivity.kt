package dev.presto.testapp

import android.app.Activity
import android.os.Bundle
import android.widget.TextView
import dev.presto.autofill.SessionHolder
import dev.presto.autofill.VaultStore
import java.io.File

class SetupActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val store = VaultStore.of(this)
        val result = runCatching {
            val source = File(getExternalFilesDir(null), "vault.presto")
            store.dir.mkdirs()
            source.copyTo(store.vaultFile, overwrite = true)
            source.delete()
            val doc = store.document()
            store.keepSecretKey(intent.getStringExtra("secret")!!, doc.vaultId())
            intent.getStringExtra("password")?.let { pw ->
                val s = store.unlock(pw, doc)
                s.lock()
            }
            SessionHolder.lock()
            "ready ${doc.vaultId()} ${doc.itemCount()} items"
        }.getOrElse { "failed $it" }
        setContentView(TextView(this).apply { text = result; tag = "setup" })
        android.util.Log.i("PrestoSetup", result)
    }
}
