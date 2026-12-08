package dev.presto.autofill

import android.text.InputType

enum class FieldKind { USERNAME, PASSWORD, NEW_PASSWORD, OTP, OTHER }

interface FormNode {
    val id: Any?
    val autofillHints: List<String>
    val inputType: Int
    val htmlTag: String?
    val htmlAttributes: Map<String, String>
    val hint: String?
    val idEntry: String?
    val text: String?
    val contentDescription: String?
    val className: String?
    val isFocused: Boolean
    val isTextField: Boolean
    val isVisible: Boolean
    val webDomain: String?
    val webScheme: String?
    val value: String?
    val children: List<FormNode>
}

data class Field(val id: Any, val kind: FieldKind, val value: String?)

data class ParsedForm(
    val packageName: String,
    val webDomain: String?,
    val webScheme: String?,
    val fields: List<Field>,
    val focused: Any?,
) {
    val usernames get() = fields.filter { it.kind == FieldKind.USERNAME }
    val passwords get() = fields.filter { it.kind == FieldKind.PASSWORD || it.kind == FieldKind.NEW_PASSWORD }
    val otps get() = fields.filter { it.kind == FieldKind.OTP }
    val isEmpty get() = usernames.isEmpty() && passwords.isEmpty() && otps.isEmpty()
    val isNewPassword get() = fields.any { it.kind == FieldKind.NEW_PASSWORD }

    val webUrl: String?
        get() = webDomain?.let { d -> (if (webScheme == "http") "http://" else "https://") + d }
}

object FormParser {
    private val OTP_HINTS = setOf("smsotpcode", "one-time-code", "otp", "2faappotpcode", "smsotpcode1", "onetimecode")
    private val USER_HINTS = setOf("username", "emailaddress", "email", "newusername")
    private val PASSWORD_HINTS = setOf("password", "current-password")
    private val NEW_PASSWORD_HINTS = setOf("newpassword", "new-password")

    private val OTP_WORDS = listOf(
        "otp", "one-time", "one time", "onetime", "2fa", "verification code", "verify code", "security code",
        "auth code", "authcode", "sms code", "인증번호", "인증 번호", "인증코드", "인증 코드", "일회용", "보안코드", "보안 코드", "확인 코드", "otp번호",
    )
    private val PASSWORD_WORDS = listOf("password", "passwd", "passcode", "pwd", "비밀번호", "비번", "패스워드", "암호")
    private val NEW_PASSWORD_WORDS = listOf("new password", "new-password", "newpassword", "confirm password", "새 비밀번호", "비밀번호 확인", "비밀번호 재입력")
    private val USER_WORDS = listOf(
        "username", "user name", "user_name", "userid", "user id", "user_id", "login", "email", "e-mail", "account",
        "아이디", "이메일", "계정", "사용자", "휴대폰 번호 또는 이메일",
    )
    private val SKIP_WORDS = listOf("search", "검색", "query", "captcha", "보안문자", "coupon", "쿠폰", "zip", "우편번호")

    fun parse(packageName: String, roots: List<FormNode>): ParsedForm {
        val walk = Walk()
        for (r in roots) walk.visit(r, null, null)
        val fields = walk.found.toMutableList()
        val pwAt = fields.indexOfFirst { it.kind == FieldKind.PASSWORD || it.kind == FieldKind.NEW_PASSWORD }
        if (pwAt >= 0 && fields.none { it.kind == FieldKind.USERNAME }) {
            val before = walk.textFields.takeWhile { it.id != fields[pwAt].id }.lastOrNull { tf -> fields.none { it.id == tf.id } }
            if (before != null) fields.add(0, before.copy(kind = FieldKind.USERNAME))
        }
        return ParsedForm(packageName, walk.webDomain, walk.webScheme, fields, walk.focused)
    }

    fun classify(node: FormNode, label: String?): FieldKind {
        val hints = node.autofillHints.map { it.lowercase().replace("_", "") }
        if (hints.any { it in OTP_HINTS }) return FieldKind.OTP
        if (hints.any { it in NEW_PASSWORD_HINTS }) return FieldKind.NEW_PASSWORD
        if (hints.any { it in PASSWORD_HINTS }) return FieldKind.PASSWORD
        if (hints.any { it in USER_HINTS }) return FieldKind.USERNAME

        val attrs = node.htmlAttributes.mapKeys { it.key.lowercase() }
        val type = attrs["type"]?.lowercase()
        val autocomplete = attrs["autocomplete"]?.lowercase() ?: ""
        if (type == "hidden" || type == "submit" || type == "button" || type == "checkbox" || type == "radio") return FieldKind.OTHER
        if ("one-time-code" in autocomplete) return FieldKind.OTP
        if ("new-password" in autocomplete) return FieldKind.NEW_PASSWORD
        if ("current-password" in autocomplete) return FieldKind.PASSWORD
        if ("username" in autocomplete || autocomplete == "email") return FieldKind.USERNAME

        val words = listOfNotNull(
            node.hint, node.idEntry, label, node.contentDescription,
            attrs["name"], attrs["id"], attrs["placeholder"], attrs["aria-label"], attrs["label"],
        ).joinToString(" | ").lowercase()
        if (SKIP_WORDS.any { it in words }) return FieldKind.OTHER
        if (OTP_WORDS.any { it in words }) return FieldKind.OTP

        val cls = node.inputType and InputType.TYPE_MASK_CLASS
        val variation = node.inputType and InputType.TYPE_MASK_VARIATION
        val passwordInput = type == "password" ||
            (cls == InputType.TYPE_CLASS_TEXT && variation in setOf(
                InputType.TYPE_TEXT_VARIATION_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            )) ||
            (cls == InputType.TYPE_CLASS_NUMBER && variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD)
        if (passwordInput || PASSWORD_WORDS.any { it in words }) {
            return if (NEW_PASSWORD_WORDS.any { it in words }) FieldKind.NEW_PASSWORD else FieldKind.PASSWORD
        }
        val emailInput = type == "email" || (cls == InputType.TYPE_CLASS_TEXT && variation in setOf(
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
        ))
        if (emailInput || USER_WORDS.any { it in words } || Regex("(^|[^a-z])id([^a-z]|$)").containsMatchIn(words)) {
            return FieldKind.USERNAME
        }
        return FieldKind.OTHER
    }

    private class Walk {
        val found = mutableListOf<Field>()
        val textFields = mutableListOf<Field>()
        var webDomain: String? = null
        var webScheme: String? = null
        var focused: Any? = null
        private var lastLabel: String? = null

        fun visit(node: FormNode, domain: String?, scheme: String?) {
            if (!node.isVisible) return
            val d = node.webDomain?.takeIf { it.isNotBlank() } ?: domain
            val s = node.webScheme?.takeIf { it.isNotBlank() } ?: scheme
            val id = node.id
            if (node.isTextField && id != null) {
                if (d != null && webDomain == null) {
                    webDomain = d.lowercase()
                    webScheme = s?.lowercase()
                }
                if (node.isFocused) focused = id
                val kind = classify(node, lastLabel)
                textFields.add(Field(id, FieldKind.OTHER, node.value))
                if (kind != FieldKind.OTHER) found.add(Field(id, kind, node.value))
                lastLabel = null
            } else if (!node.text.isNullOrBlank() && node.children.isEmpty()) {
                lastLabel = node.text
            }
            for (c in node.children) visit(c, d, s)
        }
    }
}
