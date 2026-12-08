package dev.presto.autofill

import android.os.Handler
import android.os.Looper
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricManager.Authenticators.BIOMETRIC_STRONG
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import dev.presto.ffi.PrestoException
import dev.presto.ffi.Session
import dev.presto.ffi.VaultDocument
import javax.crypto.Cipher

class UnlockFlow(
    private val activity: FragmentActivity,
    private val store: VaultStore,
    private val sheet: PrestoSheet,
    private val subtitle: String,
    private val onUnlocked: (Session) -> Unit,
) {
    private val main = Handler(Looper.getMainLooper())
    private lateinit var doc: VaultDocument
    private val vault get() = doc.vaultId()

    private val biometricsAvailable: Boolean
        get() = BiometricManager.from(activity).canAuthenticate(BIOMETRIC_STRONG) == BiometricManager.BIOMETRIC_SUCCESS

    fun start(useHeldSession: Boolean = true) {
        if (useHeldSession) SessionHolder.current()?.let { onUnlocked(it); return }
        doc = try {
            store.document()
        } catch (e: Exception) {
            sheet.showMessage(message(activity, e))
            return
        }
        val ready = store.biometricEnabled(vault) && !store.passwordCheckDue(vault) && biometricsAvailable
        sheet.showUnlock(subtitle, ready, ::biometric, ::password)
        when {
            store.biometricEnabled(vault) && store.passwordCheckDue(vault) ->
                sheet.showError(activity.getString(R.string.presto_error_password_due, store.passwordCheckDays))
            ready -> biometric()
        }
    }

    private fun prompt(cipher: Cipher, onCipher: (Cipher) -> Unit) {
        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle(activity.getString(R.string.presto_unlock_biometric_title))
            .setSubtitle(subtitle)
            .setNegativeButtonText(activity.getString(R.string.presto_unlock_use_password))
            .setAllowedAuthenticators(BIOMETRIC_STRONG)
            .build()
        BiometricPrompt(activity, ContextCompat.getMainExecutor(activity), object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                result.cryptoObject?.cipher?.let(onCipher)
            }

            override fun onAuthenticationError(code: Int, text: CharSequence) {
                if (code != BiometricPrompt.ERROR_NEGATIVE_BUTTON && code != BiometricPrompt.ERROR_USER_CANCELED &&
                    code != BiometricPrompt.ERROR_CANCELED
                ) {
                    sheet.showError(activity.getString(R.string.presto_unlock_biometric_failed))
                }
            }
        }).authenticate(info, BiometricPrompt.CryptoObject(cipher))
    }

    private fun biometric() {
        val cipher = try {
            store.biometricCipherToUnlock(vault)
        } catch (e: Exception) {
            sheet.showError(message(activity, e))
            return
        }
        prompt(cipher) { c ->
            try {
                finish(store.unlockWithBiometric(doc, c), byPassword = false)
            } catch (e: Exception) {
                sheet.showError(message(activity, e))
            }
        }
    }

    private fun password(text: String) {
        if (text.isEmpty()) return
        sheet.setBusy(true)
        sheet.showError(null)
        Thread {
            val result = runCatching { store.unlock(text, doc) }
            main.post {
                sheet.setBusy(false)
                result.onSuccess { finish(it, byPassword = true) }
                    .onFailure { sheet.showError(message(activity, it)) }
            }
        }.start()
    }

    private fun finish(session: Session, byPassword: Boolean) {
        SessionHolder.keep(session)
        if (byPassword && store.canOfferBiometric(vault, biometricsAvailable)) {
            sheet.showBiometricOffer(store.passwordCheckDays, onEnable = {
                runCatching { store.biometricCipherToEnable(vault) }.onSuccess { cipher ->
                    prompt(cipher) { c ->
                        runCatching { store.enableBiometric(session, c) }
                        onUnlocked(session)
                    }
                }.onFailure { onUnlocked(session) }
            }, onLater = {
                store.declineBiometric(vault)
                onUnlocked(session)
            })
            return
        }
        onUnlocked(session)
    }
}

fun message(activity: android.content.Context, e: Throwable): String = when (e) {
    is StoreException -> when (e.kind) {
        StoreException.Kind.NO_VAULT -> activity.getString(R.string.presto_error_no_vault)
        StoreException.Kind.NO_SECRET_KEY -> activity.getString(R.string.presto_error_no_secret)
        StoreException.Kind.BIOMETRIC_OFF -> activity.getString(R.string.presto_unlock_use_password)
        StoreException.Kind.BIOMETRIC_OUT_OF_DATE -> activity.getString(R.string.presto_error_bio_out_of_date)
        StoreException.Kind.PASSWORD_CHECK_DUE -> activity.getString(R.string.presto_error_password_due, e.days)
    }
    is PrestoException.WrongSecret -> activity.getString(R.string.presto_unlock_wrong)
    is PrestoException.OtherSite -> activity.getString(R.string.presto_error_other_site)
    is PrestoException.Insecure -> activity.getString(R.string.presto_error_insecure)
    is PrestoException.KeyOutOfDate -> activity.getString(R.string.presto_error_bio_out_of_date)
    is PrestoException.RelyingParty -> activity.getString(R.string.presto_error_relying_party, e.rpId)
    is PrestoException.Exists -> activity.getString(R.string.presto_passkey_exists, e.title)
    else -> activity.getString(R.string.presto_error_generic, e.message ?: e.javaClass.simpleName)
}
