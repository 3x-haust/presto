package dev.presto.testapp

import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPasswordOption
import androidx.credentials.PasswordCredential
import androidx.credentials.exceptions.GetCredentialException

class LoginActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pad = (24 * resources.displayMetrics.density).toInt()
        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad * 3, pad, pad)
            gravity = Gravity.TOP
        }
        fun label(t: String) = TextView(this).apply { text = t; textSize = 14f; setPadding(0, pad / 2, 0, 0) }
        col.addView(TextView(this).apply { text = "로그인"; textSize = 26f })
        col.addView(label("아이디"))
        col.addView(EditText(this).apply { tag = "id"; inputType = InputType.TYPE_CLASS_TEXT; id = 1001 })
        col.addView(label("비밀번호"))
        col.addView(EditText(this).apply {
            tag = "pw"; id = 1002
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        })
        col.addView(label("인증번호"))
        col.addView(EditText(this).apply { tag = "otp"; inputType = InputType.TYPE_CLASS_NUMBER; id = 1003 })
        col.addView(Button(this).apply { text = "로그인"; setOnClickListener { finish() } })
        val status = TextView(this).apply { tag = "status" }
        col.addView(Button(this).apply {
            text = "Credential Manager"
            tag = "credman"
            setOnClickListener {
                CredentialManager.create(this@LoginActivity).getCredentialAsync(
                    this@LoginActivity,
                    GetCredentialRequest(listOf(GetPasswordOption())),
                    null,
                    mainExecutor,
                    object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
                        override fun onResult(result: GetCredentialResponse) {
                            val c = result.credential as? PasswordCredential
                            status.text = c?.let { "credman ${it.id} ${"•".repeat(it.password.length)}" } ?: "credman ${result.credential.type}"
                        }
                        override fun onError(e: GetCredentialException) { status.text = "credman error ${e.type}" }
                    },
                )
            }
        })
        col.addView(status)
        setContentView(col)
    }
}
