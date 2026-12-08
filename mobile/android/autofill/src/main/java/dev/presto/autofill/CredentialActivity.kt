package dev.presto.autofill

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.annotation.RequiresApi
import androidx.appcompat.app.AppCompatActivity
import androidx.credentials.CreatePasswordRequest
import androidx.credentials.CreatePasswordResponse
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PasswordCredential
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialUnknownException
import androidx.credentials.exceptions.GetCredentialUnknownException
import androidx.credentials.provider.CallingAppInfo
import androidx.credentials.provider.PendingIntentHandler
import dev.presto.ffi.Caller
import dev.presto.ffi.LoginDraft
import dev.presto.ffi.PasskeyAssertRequest
import dev.presto.ffi.PasskeyCreateRequest
import dev.presto.ffi.PrestoException
import dev.presto.ffi.Session

@RequiresApi(34)
class CredentialActivity : AppCompatActivity() {
    private lateinit var sheet: PrestoSheet
    private lateinit var store: VaultStore
    private val main = Handler(Looper.getMainLooper())
    private val kind get() = intent.getStringExtra(PrestoCredentialService.EXTRA_KIND)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        store = VaultStore.of(this)
        sheet = PrestoSheet(this) { cancel() }
        sheet.install()
        val app = when (kind) {
            "create-password", "create-passkey" -> PendingIntentHandler.retrieveProviderCreateCredentialRequest(intent)?.callingAppInfo
            "unlock" -> PendingIntentHandler.retrieveBeginGetCredentialRequest(intent)?.callingAppInfo
            else -> PendingIntentHandler.retrieveProviderGetCredentialRequest(intent)?.callingAppInfo
        }
        val target = PrestoCredentialService.target(this, app)
        val subtitle = when (kind) {
            "get-passkey" -> getString(R.string.presto_unlock_for_passkey, target.label(this))
            "create-passkey" -> getString(R.string.presto_unlock_for_passkey_save, rpOfCreate() ?: target.label(this))
            "create-password" -> getString(R.string.presto_unlock_for_save, target.label(this))
            else -> getString(R.string.presto_unlock_for_fill, target.label(this))
        }
        UnlockFlow(this, store, sheet, subtitle) { s -> unlocked(s, app, target) }.start()
    }

    private fun rpOfCreate(): String? {
        val req = PendingIntentHandler.retrieveProviderCreateCredentialRequest(intent)?.callingRequest as? CreatePublicKeyCredentialRequest
        return req?.let { runCatching { Passkeys.parseCreate(it.requestJson, null).rpId }.getOrNull() }
    }

    private fun cancel() {
        setResult(Activity.RESULT_CANCELED)
        finish()
    }

    private fun done(result: Intent) {
        setResult(Activity.RESULT_OK, result)
        finish()
    }

    private fun background(work: () -> Unit) = Thread {
        try {
            work()
        } catch (e: Exception) {
            main.post { sheet.showError(message(this, e)); if (e !is PrestoException.Exists) failed(e) }
        }
    }.start()

    private fun failed(e: Exception) {
        val result = Intent()
        when (kind) {
            "create-password", "create-passkey" ->
                PendingIntentHandler.setCreateCredentialException(result, CreateCredentialUnknownException(e.message))
            else -> PendingIntentHandler.setGetCredentialException(result, GetCredentialUnknownException(e.message))
        }
        main.postDelayed({ setResult(Activity.RESULT_OK, result); finish() }, 1800)
    }

    private fun caller(app: CallingAppInfo?, rpId: String): Pair<Caller, String?> {
        app ?: return Caller.System to null
        val origin = if (app.isOriginPopulated()) runCatching { app.getOrigin(Browsers.allowlist(this)) }.getOrNull() else null
        if (origin != null) return Caller.Web(origin) to origin
        val verified = AssetLinks.verify(this, app.packageName, listOf(rpId))
        val cert = Browsers.signingCertSha256(this, app.packageName).firstOrNull()
        return Caller.App(app.packageName, verified) to cert?.let(Passkeys::appOrigin)
    }

    private fun unlocked(s: Session, app: CallingAppInfo?, target: Target) {
        when (kind) {
            "unlock" -> {
                store.writeIdentities(s)
                done(Intent())
            }
            "get-password" -> {
                val item = intent.getStringExtra(PrestoCredentialService.EXTRA_ITEM) ?: return cancel()
                runCatching { s.fill(item, target.service) }
                    .onSuccess { p ->
                        val result = Intent()
                        PendingIntentHandler.setGetCredentialResponse(result, GetCredentialResponse(PasswordCredential(p.username, p.password)))
                        done(result)
                    }
                    .onFailure { sheet.showMessage(message(this, it)) }
            }
            "get-passkey" -> getPasskey(s, app)
            "create-password" -> {
                val req = PendingIntentHandler.retrieveProviderCreateCredentialRequest(intent)?.callingRequest as? CreatePasswordRequest
                    ?: return cancel()
                val title = if (target.web == null) target.app?.let { appLabel(it) } else null
                runCatching {
                    s.saveLogin(LoginDraft(target.service, title, req.id, req.password))
                    store.save(s)
                }.onSuccess {
                    val result = Intent()
                    PendingIntentHandler.setCreateCredentialResponse(result, CreatePasswordResponse())
                    done(result)
                }.onFailure { sheet.showMessage(message(this, it)) }
            }
            "create-passkey" -> createPasskey(s, app)
            else -> cancel()
        }
    }

    private fun getPasskey(s: Session, app: CallingAppInfo?) {
        val req = PendingIntentHandler.retrieveProviderGetCredentialRequest(intent) ?: return cancel()
        val option = req.credentialOptions.filterIsInstance<GetPublicKeyCredentialOption>().firstOrNull() ?: return cancel()
        val credential = intent.getStringExtra(PrestoCredentialService.EXTRA_CREDENTIAL) ?: return cancel()
        sheet.showWorking()
        background {
            val opts = Passkeys.parseGet(option.requestJson, null)
            val (caller, origin) = caller(app, opts.rpId)
            val clientData = if (option.clientDataHash == null) {
                Passkeys.clientDataJson("webauthn.get", opts.challenge, origin ?: error("unknown caller"), app?.packageName)
            } else null
            val hash = option.clientDataHash ?: Passkeys.sha256(clientData!!)
            val a = s.passkeyAssert(PasskeyAssertRequest(opts.rpId, caller, unb64(credential), hash, true))
            val result = Intent()
            PendingIntentHandler.setGetCredentialResponse(result, GetCredentialResponse(PublicKeyCredential(Passkeys.assertionJson(a, clientData))))
            main.post { done(result) }
        }
    }

    private fun createPasskey(s: Session, app: CallingAppInfo?) {
        val req = PendingIntentHandler.retrieveProviderCreateCredentialRequest(intent)?.callingRequest as? CreatePublicKeyCredentialRequest
            ?: return cancel()
        val opts = runCatching { Passkeys.parseCreate(req.requestJson, null) }.getOrElse { return sheet.showMessage(message(this, it)) }
        if (!opts.es256) return sheet.showMessage(getString(R.string.presto_error_generic, "ES256"))
        val targets: List<Pair<String?, String>> = runCatching {
            s.loginsFor(Target("https://${opts.rpId}", null).service).map { it.id to (it.title + (it.username?.let { u -> " · $u" } ?: "")) }
        }.getOrDefault(emptyList()) + (null to getString(R.string.presto_passkey_new_login))
        sheet.showPasskeySave(opts.rpId, opts.userName, targets) { chosen ->
            sheet.showError(null)
            background {
                val (caller, origin) = caller(app, opts.rpId)
                val clientData = if (req.clientDataHash == null) {
                    Passkeys.clientDataJson("webauthn.create", opts.challenge, origin ?: error("unknown caller"), app?.packageName)
                } else null
                val reg = s.passkeyCreate(PasskeyCreateRequest(opts.rpId, caller, opts.userId, opts.userName, opts.displayName, opts.exclude, chosen))
                store.save(s)
                val result = Intent()
                PendingIntentHandler.setCreateCredentialResponse(result, CreatePublicKeyCredentialResponse(Passkeys.registrationJson(reg, clientData)))
                main.post { done(result) }
            }
        }
    }

    private fun appLabel(pkg: String): String? = runCatching {
        packageManager.getApplicationLabel(packageManager.getApplicationInfo(pkg, 0)).toString()
    }.getOrNull()
}
