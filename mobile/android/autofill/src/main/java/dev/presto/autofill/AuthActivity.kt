package dev.presto.autofill

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.IntentSender
import android.os.Build
import android.os.Bundle
import android.service.autofill.Dataset
import android.view.autofill.AutofillId
import android.view.autofill.AutofillManager
import android.view.autofill.AutofillValue
import android.app.PendingIntent
import androidx.appcompat.app.AppCompatActivity
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import dev.presto.ffi.ItemSummary
import dev.presto.ffi.Session

class AuthActivity : AppCompatActivity() {
    companion object {
        const val EXTRA_TARGET = "dev.presto.autofill.TARGET"
        const val EXTRA_ITEM = "dev.presto.autofill.ITEM"
        const val EXTRA_CODES = "dev.presto.autofill.CODES"
        const val EXTRA_USERNAMES = "dev.presto.autofill.USERNAMES"
        const val EXTRA_PASSWORDS = "dev.presto.autofill.PASSWORDS"
        const val EXTRA_OTPS = "dev.presto.autofill.OTPS"
        const val EXTRA_DEMO = "dev.presto.autofill.DEMO"

        private var requestCode = 1

        fun intentSender(
            context: Context,
            target: Target,
            item: String?,
            codes: Boolean,
            form: ParsedForm,
        ): IntentSender {
            val i = Intent(context, AuthActivity::class.java)
                .putExtra(EXTRA_TARGET, target.encode())
                .putExtra(EXTRA_ITEM, item)
                .putExtra(EXTRA_CODES, codes)
                .putParcelableArrayListExtra(EXTRA_USERNAMES, ArrayList(form.usernames.map { it.id as AutofillId }))
                .putParcelableArrayListExtra(EXTRA_PASSWORDS, ArrayList(form.passwords.map { it.id as AutofillId }))
                .putParcelableArrayListExtra(EXTRA_OTPS, ArrayList(form.otps.map { it.id as AutofillId }))
            val flags = PendingIntent.FLAG_CANCEL_CURRENT or
                (if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0)
            return PendingIntent.getActivity(context, requestCode++, i, flags).intentSender
        }
    }

    private lateinit var sheet: PrestoSheet
    private lateinit var store: VaultStore
    private lateinit var target: Target
    private var session: Session? = null
    private var codes = false
    private var query = ""
    private val label by lazy { target.label(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        store = VaultStore.of(this)
        target = Target.decode(intent.getStringExtra(EXTRA_TARGET)) ?: Target(null, null)
        codes = intent.getBooleanExtra(EXTRA_CODES, false)
        sheet = PrestoSheet(this) { cancel() }
        sheet.install()
        val subtitle = getString(if (codes) R.string.presto_unlock_for_code else R.string.presto_unlock_for_fill, label)
        UnlockFlow(this, store, sheet, subtitle, ::unlocked).start(useHeldSession = !intent.getBooleanExtra(EXTRA_DEMO, false))
    }

    private fun cancel() {
        setResult(Activity.RESULT_CANCELED)
        finish()
    }

    private fun unlocked(s: Session) {
        session = s
        val item = intent.getStringExtra(EXTRA_ITEM)
        if (item != null) {
            fill(item)
            return
        }
        sheet.showPicker(query, sections(), onQuery = { q -> query = q; sheet.rerender(sections()) }, onPick = ::pick)
    }

    private fun matching(): List<ItemSummary> {
        val s = session ?: return emptyList()
        val all = if (codes) s.codesFor(target.service) else s.loginsFor(target.service)
        if (query.isEmpty()) return all
        val hits = s.search(query).map { it.id }.toSet()
        return all.filter { it.id in hits }
    }

    private fun sections(): List<RowSection> {
        val s = session ?: return emptyList()
        val match = matching()
        val ids = match.map { it.id }.toSet()
        val others = s.search(query).filter {
            it.kind == "login" && it.id !in ids && (if (codes) it.hasTotp else it.hasPassword || it.username != null)
        }
        val empty = when {
            match.isNotEmpty() -> null
            others.isEmpty() && query.isEmpty() -> getString(R.string.presto_picker_vault_empty) to null
            else -> getString(R.string.presto_picker_empty_title, label) to getString(R.string.presto_picker_empty_body)
        }
        return listOf(
            RowSection(getString(R.string.presto_picker_this_site, label), match.map(::row), empty),
            RowSection(getString(if (codes) R.string.presto_picker_codes_all else R.string.presto_picker_all), others.map(::row)),
        )
    }

    private fun row(i: ItemSummary): Row {
        val otp = if (codes) runCatching { session?.oneTimeCode(i.id, target.service) }.getOrNull() else null
        val code = otp?.code
        return Row(
            i.id, i.title, i.username ?: i.sites.firstOrNull().orEmpty(),
            badge = when {
                i.hasTotp -> getString(R.string.presto_badge_2fa)
                i.passkeys > 0u -> getString(R.string.presto_badge_passkey)
                else -> null
            },
            code = code?.let { if (it.length == 6) it.substring(0, 3) + " " + it.substring(3) else it },
            codeLeft = otp?.let { it.secondsLeft.toFloat() / it.period.toFloat().coerceAtLeast(1f) },
        )
    }

    private fun pick(r: Row) {
        if (matching().any { it.id == r.key }) {
            fill(r.key)
            return
        }
        MaterialAlertDialogBuilder(this)
            .setTitle(getString(R.string.presto_picker_link_title, r.title, label))
            .setMessage(getString(R.string.presto_picker_link_body, label))
            .setPositiveButton(R.string.presto_picker_link_confirm) { _, _ ->
                val s = session ?: return@setPositiveButton
                runCatching {
                    s.rememberSite(r.key, target.service)
                    store.save(s)
                }.onSuccess { fill(r.key) }.onFailure { sheet.showError(message(this, it)) }
            }
            .setNegativeButton(R.string.presto_cancel, null)
            .show()
    }

    @Suppress("DEPRECATION")
    private fun ids(name: String): List<AutofillId> =
        if (Build.VERSION.SDK_INT >= 33) intent.getParcelableArrayListExtra(name, AutofillId::class.java).orEmpty()
        else intent.getParcelableArrayListExtra<AutofillId>(name).orEmpty()

    private fun fill(item: String) {
        val s = session ?: return
        if (intent.getBooleanExtra(EXTRA_DEMO, false)) {
            runCatching { if (codes) s.oneTimeCode(item, target.service) else s.fill(item, target.service) }
                .onSuccess { setResult(Activity.RESULT_OK); finish() }
                .onFailure { sheet.showError(message(this, it)) }
            return
        }
        val dataset = try {
            if (codes) {
                val code = s.oneTimeCode(item, target.service).code
                Datasets.values(ids(EXTRA_OTPS).map { it to code })
            } else {
                val p = s.fill(item, target.service)
                val pairs = ids(EXTRA_USERNAMES).map { it to p.username } + ids(EXTRA_PASSWORDS).map { it to p.password } +
                    (p.totp?.let { t -> ids(EXTRA_OTPS).map { it to t } } ?: emptyList())
                Datasets.values(pairs)
            }
        } catch (e: Exception) {
            sheet.showError(message(this, e))
            return
        }
        setResult(Activity.RESULT_OK, Intent().putExtra(AutofillManager.EXTRA_AUTHENTICATION_RESULT, dataset))
        finish()
    }
}

object Datasets {
    @Suppress("DEPRECATION")
    fun values(pairs: List<Pair<AutofillId, String>>): Dataset {
        val b = Dataset.Builder()
        for ((id, v) in pairs) b.setValue(id, AutofillValue.forText(v))
        return b.build()
    }
}
