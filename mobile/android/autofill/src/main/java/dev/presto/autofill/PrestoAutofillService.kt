package dev.presto.autofill

import android.annotation.SuppressLint
import android.app.PendingIntent
import android.app.slice.Slice
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.IntentSender
import android.graphics.drawable.Icon
import android.os.Build
import android.os.CancellationSignal
import android.service.autofill.AutofillService
import android.service.autofill.Dataset
import android.service.autofill.FillCallback
import android.service.autofill.FillRequest
import android.service.autofill.FillResponse
import android.service.autofill.InlinePresentation
import android.service.autofill.SaveCallback
import android.service.autofill.SaveInfo
import android.service.autofill.SaveRequest
import android.view.autofill.AutofillId
import android.view.autofill.AutofillValue
import android.widget.RemoteViews
import android.widget.inline.InlinePresentationSpec
import androidx.autofill.inline.UiVersions
import androidx.autofill.inline.v1.InlineSuggestionUi
import dev.presto.ffi.LoginDraft
import dev.presto.ffi.Session

class PrestoAutofillService : AutofillService() {
    private val store by lazy { VaultStore.of(this) }

    private val screenOff = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = SessionHolder.lock()
    }

    override fun onCreate() {
        super.onCreate()
        registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF))
    }

    override fun onDestroy() {
        runCatching { unregisterReceiver(screenOff) }
        super.onDestroy()
    }

    override fun onFillRequest(request: FillRequest, cancellationSignal: CancellationSignal, callback: FillCallback) {
        val structure = request.fillContexts.lastOrNull()?.structure ?: return callback.onSuccess(null)
        if (structure.activityComponent?.className?.startsWith("dev.presto.autofill.") == true) return callback.onSuccess(null)
        val form = structure.parse()
        if (form.isEmpty) return callback.onSuccess(null)
        val response = runCatching { build(form, request) }.getOrNull()
        callback.onSuccess(response)
    }

    fun targetFor(form: ParsedForm): Target {
        val pkg = form.packageName
        val verified = AssetLinks.cachedDomains(this, pkg)
        val web = form.webUrl
        if (web != null && (Browsers.isBrowser(this, pkg) || verified.any { dev.presto.ffi.serviceKeys(Target(web, null).service).contains(it) })) {
            return Target(web, null)
        }
        if (verified.isEmpty()) Thread { AssetLinks.verify(applicationContext, pkg) }.start()
        return Target(null, pkg, verified)
    }

    private fun build(form: ParsedForm, request: FillRequest): FillResponse? {
        val target = targetFor(form)
        val codes = form.otps.isNotEmpty() && form.passwords.isEmpty()
        val fields = if (codes) form.otps else form.usernames + form.passwords + form.otps
        if (fields.isEmpty()) return null
        val specs = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) request.inlineSuggestionsRequest?.inlinePresentationSpecs else null
        val maxInline = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) request.inlineSuggestionsRequest?.maxSuggestionCount ?: 0 else 0
        val index = store.identities()
        val session = SessionHolder.current()
        val entries = (if (codes) index.codesFor(target) else index.passwordsFor(target)).take(6)
        val response = FillResponse.Builder()
        var count = 0
        fun spec(i: Int) = specs?.let { if (it.isEmpty()) null else it[minOf(i, it.size - 1)] }

        for (e in entries) {
            val title = e.title
            val sub = e.user.ifEmpty { target.label(this) }
            val inline = if (count < maxInline - 1) inline(spec(count), title, sub) else null
            val dataset = if (session != null) {
                filled(session, e.item, target, form, codes, title, sub, inline)
            } else null
            response.addDataset(dataset ?: locked(target, e.item, codes, form, title, sub, inline))
            count++
        }
        val openInline = if (count < maxInline) inline(spec(count), getString(R.string.presto_suggestion_open),
            if (session == null) getString(R.string.presto_suggestion_locked) else getString(R.string.presto_suggestion_open_sub)) else null
        response.addDataset(locked(target, null, codes, form, getString(R.string.presto_suggestion_open),
            getString(R.string.presto_suggestion_open_sub), openInline))

        if (!codes && form.passwords.isNotEmpty()) {
            val type = SaveInfo.SAVE_DATA_TYPE_PASSWORD or (if (form.usernames.isNotEmpty()) SaveInfo.SAVE_DATA_TYPE_USERNAME else 0)
            val save = SaveInfo.Builder(type, form.passwords.map { it.id as AutofillId }.toTypedArray())
            if (form.usernames.isNotEmpty()) save.setOptionalIds(form.usernames.map { it.id as AutofillId }.toTypedArray())
            save.setFlags(SaveInfo.FLAG_SAVE_ON_ALL_VIEWS_INVISIBLE)
            response.setSaveInfo(save.build())
        }
        return response.build()
    }

    private fun presentation(title: String, sub: String) = RemoteViews(packageName, R.layout.presto_suggestion).apply {
        setTextViewText(R.id.presto_suggestion_title, title)
        setTextViewText(R.id.presto_suggestion_subtitle, sub)
    }

    @SuppressLint("NewApi", "RestrictedApi")
    private fun inline(spec: InlinePresentationSpec?, title: String, sub: String): InlinePresentation? {
        if (spec == null || Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return null
        if (!UiVersions.getVersions(spec.style).contains(UiVersions.INLINE_UI_VERSION_1)) return null
        val attribution = PendingIntent.getActivity(this, 0, Intent(this, AuthActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val slice: Slice = InlineSuggestionUi.newContentBuilder(attribution)
            .setTitle(title)
            .setSubtitle(sub)
            .setStartIcon(Icon.createWithResource(this, R.drawable.presto_mark))
            .setContentDescription("$title, $sub")
            .build().slice
        return InlinePresentation(slice, spec, false)
    }

    @Suppress("DEPRECATION")
    private fun Dataset.Builder.put(id: AutofillId, value: AutofillValue?, rv: RemoteViews, inline: InlinePresentation?) {
        if (inline != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) setValue(id, value, rv, inline)
        else setValue(id, value, rv)
    }

    private fun filled(
        session: Session, item: String, target: Target, form: ParsedForm, codes: Boolean,
        title: String, sub: String, inline: InlinePresentation?,
    ): Dataset? = runCatching {
        val rv = presentation(title, sub)
        val b = Dataset.Builder()
        if (codes) {
            val code = session.oneTimeCode(item, target.service).code
            form.otps.forEach { b.put(it.id as AutofillId, AutofillValue.forText(code), rv, inline) }
        } else {
            val p = session.fill(item, target.service)
            form.usernames.forEach { b.put(it.id as AutofillId, AutofillValue.forText(p.username), rv, inline) }
            form.passwords.forEach { b.put(it.id as AutofillId, AutofillValue.forText(p.password), rv, inline) }
            p.totp?.let { t -> form.otps.forEach { b.put(it.id as AutofillId, AutofillValue.forText(t), rv, inline) } }
        }
        b.build()
    }.getOrNull()

    private fun locked(
        target: Target, item: String?, codes: Boolean, form: ParsedForm,
        title: String, sub: String, inline: InlinePresentation?,
    ): Dataset {
        val rv = presentation(title, sub)
        val b = Dataset.Builder()
        val ids = if (codes) form.otps else form.usernames + form.passwords + form.otps
        ids.forEach { b.put(it.id as AutofillId, null, rv, inline) }
        b.setAuthentication(sender(target, item, codes, form))
        return b.build()
    }

    private fun sender(target: Target, item: String?, codes: Boolean, form: ParsedForm): IntentSender =
        AuthActivity.intentSender(this, target, item, codes, form)

    override fun onSaveRequest(request: SaveRequest, callback: SaveCallback) {
        val forms = request.fillContexts.map { it.structure.parse() }
        val form = forms.lastOrNull() ?: return callback.onSuccess()
        val username = forms.flatMap { it.usernames }.lastOrNull { !it.value.isNullOrEmpty() }?.value.orEmpty()
        val password = forms.flatMap { f -> f.fields.filter { it.kind == FieldKind.NEW_PASSWORD } }.lastOrNull { !it.value.isNullOrEmpty() }?.value
            ?: forms.flatMap { it.passwords }.lastOrNull { !it.value.isNullOrEmpty() }?.value
        if (password.isNullOrEmpty()) return callback.onSuccess()
        val target = targetFor(form)
        val title = if (target.web == null) appLabel(form.packageName) else null
        val draft = LoginDraft(target.service, title, username, password)
        val ok = runCatching {
            val s = SessionHolder.current()
            if (s != null) {
                s.saveLogin(draft)
                store.save(s)
                true
            } else {
                store.saveSealed(draft)
            }
        }.getOrDefault(false)
        if (ok) callback.onSuccess() else callback.onFailure(getString(R.string.presto_error_no_vault))
    }

    private fun appLabel(pkg: String): String? = runCatching {
        packageManager.getApplicationLabel(packageManager.getApplicationInfo(pkg, 0)).toString()
    }.getOrNull()
}
