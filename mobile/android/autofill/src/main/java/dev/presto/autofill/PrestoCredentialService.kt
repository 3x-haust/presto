package dev.presto.autofill

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.CancellationSignal
import android.os.OutcomeReceiver
import androidx.annotation.RequiresApi
import androidx.credentials.exceptions.ClearCredentialException
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.CreateCredentialUnknownException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.provider.AuthenticationAction
import androidx.credentials.provider.BeginCreateCredentialRequest
import androidx.credentials.provider.BeginCreateCredentialResponse
import androidx.credentials.provider.BeginCreatePasswordCredentialRequest
import androidx.credentials.provider.BeginCreatePublicKeyCredentialRequest
import androidx.credentials.provider.BeginGetCredentialRequest
import androidx.credentials.provider.BeginGetCredentialResponse
import androidx.credentials.provider.BeginGetPasswordOption
import androidx.credentials.provider.BeginGetPublicKeyCredentialOption
import androidx.credentials.provider.CallingAppInfo
import androidx.credentials.provider.CreateEntry
import androidx.credentials.provider.CredentialEntry
import androidx.credentials.provider.CredentialProviderService
import androidx.credentials.provider.PasswordCredentialEntry
import androidx.credentials.provider.ProviderClearCredentialStateRequest
import androidx.credentials.provider.PublicKeyCredentialEntry

@RequiresApi(34)
class PrestoCredentialService : CredentialProviderService() {
    private val store by lazy { VaultStore.of(this) }

    companion object {
        const val EXTRA_ITEM = "dev.presto.credentials.ITEM"
        const val EXTRA_CREDENTIAL = "dev.presto.credentials.CREDENTIAL"
        const val EXTRA_KIND = "dev.presto.credentials.KIND"
        private var code = 100

        fun pending(context: Context, kind: String, item: String? = null, credential: String? = null): PendingIntent {
            val i = Intent(context, CredentialActivity::class.java)
                .putExtra(EXTRA_KIND, kind)
                .putExtra(EXTRA_ITEM, item)
                .putExtra(EXTRA_CREDENTIAL, credential)
            return PendingIntent.getActivity(context, code++, i, PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        }

        fun target(context: Context, app: CallingAppInfo?): Target {
            if (app == null) return Target(null, null)
            val origin = if (app.isOriginPopulated()) runCatching { app.getOrigin(Browsers.allowlist(context)) }.getOrNull() else null
            if (origin != null) return Target(origin, null)
            return Target(null, app.packageName, AssetLinks.cachedDomains(context, app.packageName))
        }
    }

    override fun onBeginGetCredentialRequest(
        request: BeginGetCredentialRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<BeginGetCredentialResponse, GetCredentialException>,
    ) {
        val index = store.identities()
        val target = target(this, request.callingAppInfo)
        val entries = mutableListOf<CredentialEntry>()
        for (option in request.beginGetCredentialOptions) {
            when (option) {
                is BeginGetPasswordOption -> for (e in index.passwordsFor(target)) {
                    entries.add(PasswordCredentialEntry.Builder(this, e.user.ifEmpty { e.title },
                        pending(this, "get-password", e.item), option).setDisplayName(e.title).build())
                }
                is BeginGetPublicKeyCredentialOption -> {
                    val opts = runCatching { Passkeys.parseGet(option.requestJson, null) }.getOrNull() ?: continue
                    val allow = opts.allow.map(::b64).toSet()
                    for (p in index.passkeysFor(opts.rpId)) {
                        if (allow.isNotEmpty() && p.credentialId !in allow) continue
                        entries.add(PublicKeyCredentialEntry.Builder(this, p.user.ifEmpty { p.title },
                            pending(this, "get-passkey", p.item, p.credentialId), option).setDisplayName(p.title).build())
                    }
                }
            }
        }
        val response = BeginGetCredentialResponse.Builder().setCredentialEntries(entries)
        if (index.vault == null || entries.isEmpty()) {
            response.addAuthenticationAction(AuthenticationAction(getString(R.string.presto_suggestion_open), pending(this, "unlock")))
        }
        callback.onResult(response.build())
    }

    override fun onBeginCreateCredentialRequest(
        request: BeginCreateCredentialRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<BeginCreateCredentialResponse, CreateCredentialException>,
    ) {
        val kind = when (request) {
            is BeginCreatePasswordCredentialRequest -> "create-password"
            is BeginCreatePublicKeyCredentialRequest -> "create-passkey"
            else -> return callback.onError(CreateCredentialUnknownException("unsupported"))
        }
        val entry = CreateEntry.Builder(getString(R.string.presto_app_name), pending(this, kind))
            .setDescription(getString(R.string.presto_passkey_save_body))
            .build()
        callback.onResult(BeginCreateCredentialResponse.Builder().addCreateEntry(entry).build())
    }

    override fun onClearCredentialStateRequest(
        request: ProviderClearCredentialStateRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<Void?, ClearCredentialException>,
    ) {
        callback.onResult(null)
    }
}
