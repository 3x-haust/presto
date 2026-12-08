package dev.presto.autofill

import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

interface KeyVault {
    class KeyGone : Exception()

    fun seal(alias: String, plain: ByteArray): String
    fun open(alias: String, sealed: String): ByteArray
    fun newBiometricCipher(alias: String): Cipher
    fun biometricCipherFor(alias: String, sealed: String): Cipher
    fun sealWith(cipher: Cipher, plain: ByteArray): String
    fun openWith(cipher: Cipher, sealed: String): ByteArray
    fun delete(alias: String)

    companion object {
        const val SECRET_ALIAS = "presto.secret-key"
        fun biometricAlias(vault: String) = "presto.vault-key.$vault"
    }
}

class AndroidKeyVault : KeyVault {
    private val ks: KeyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    private fun key(alias: String, biometric: Boolean): SecretKey {
        (ks.getKey(alias, null) as? SecretKey)?.let { return it }
        val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
        if (biometric) {
            spec.setUserAuthenticationRequired(true)
            spec.setInvalidatedByBiometricEnrollment(true)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                spec.setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
            }
        }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(spec.build())
        return gen.generateKey()
    }

    private fun pack(iv: ByteArray, body: ByteArray) = b64(iv) + "." + b64(body)

    private fun unpack(sealed: String): Pair<ByteArray, ByteArray> {
        val (iv, body) = sealed.split(".", limit = 2)
        return unb64(iv) to unb64(body)
    }

    override fun seal(alias: String, plain: ByteArray): String {
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.ENCRYPT_MODE, key(alias, false))
        return pack(c.iv, c.doFinal(plain))
    }

    override fun open(alias: String, sealed: String): ByteArray {
        val (iv, body) = unpack(sealed)
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.DECRYPT_MODE, key(alias, false), GCMParameterSpec(128, iv))
        return c.doFinal(body)
    }

    override fun newBiometricCipher(alias: String): Cipher {
        delete(alias)
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.ENCRYPT_MODE, key(alias, true))
        return c
    }

    override fun biometricCipherFor(alias: String, sealed: String): Cipher {
        val k = ks.getKey(alias, null) as? SecretKey ?: throw KeyVault.KeyGone()
        val (iv, _) = unpack(sealed)
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        try {
            c.init(Cipher.DECRYPT_MODE, k, GCMParameterSpec(128, iv))
        } catch (e: KeyPermanentlyInvalidatedException) {
            throw KeyVault.KeyGone()
        }
        return c
    }

    override fun sealWith(cipher: Cipher, plain: ByteArray) = pack(cipher.iv, cipher.doFinal(plain))

    override fun openWith(cipher: Cipher, sealed: String): ByteArray = cipher.doFinal(unpack(sealed).second)

    override fun delete(alias: String) {
        if (ks.containsAlias(alias)) ks.deleteEntry(alias)
    }
}
