package dev.presto.testapp

import android.content.Intent
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity
import dev.presto.autofill.AuthActivity
import dev.presto.autofill.PrestoSheet
import dev.presto.autofill.Target

class DemoActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val screen = intent.getStringExtra("screen")
        if (screen == "unlock" || screen == "codes") {
            val target = Target(intent.getStringExtra("web"), intent.getStringExtra("app") ?: if (intent.getStringExtra("web") == null) packageName else null)
            startActivity(Intent(this, AuthActivity::class.java)
                .putExtra(AuthActivity.EXTRA_TARGET, target.encode())
                .putExtra(AuthActivity.EXTRA_CODES, screen == "codes")
                .putExtra(AuthActivity.EXTRA_DEMO, true))
            finish()
            return
        }
        val sheet = PrestoSheet(this) { finish() }
        sheet.install()
        when (screen) {
            "bio" -> sheet.showBiometricOffer(30, {}, {})
            else -> sheet.showPasskeySave(
                "github.com", "octo",
                listOf("a" to "GitHub · octo", null to getString(dev.presto.autofill.R.string.presto_passkey_new_login)),
            ) {}
        }
    }
}
