package dev.presto.autofill

import android.text.InputType
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class FakeNode(
    override val id: Any? = null,
    override val autofillHints: List<String> = emptyList(),
    override val inputType: Int = 0,
    override val htmlTag: String? = null,
    override val htmlAttributes: Map<String, String> = emptyMap(),
    override val hint: String? = null,
    override val idEntry: String? = null,
    override val text: String? = null,
    override val contentDescription: String? = null,
    override val className: String? = null,
    override val isFocused: Boolean = false,
    override val isTextField: Boolean = id != null,
    override val isVisible: Boolean = true,
    override val webDomain: String? = null,
    override val webScheme: String? = null,
    override val value: String? = null,
    override val children: List<FormNode> = emptyList(),
) : FormNode

class FormParserTest {
    private val text = InputType.TYPE_CLASS_TEXT
    private val password = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD

    private fun kinds(f: ParsedForm) = f.fields.map { it.id to it.kind }

    @Test
    fun koreanLabelsBeforeFields() {
        val root = FakeNode(children = listOf(
            FakeNode(text = "아이디"), FakeNode(id = 1, inputType = text),
            FakeNode(text = "비밀번호"), FakeNode(id = 2, inputType = text),
            FakeNode(text = "인증번호"), FakeNode(id = 3, inputType = InputType.TYPE_CLASS_NUMBER),
        ))
        val f = FormParser.parse("com.example", listOf(root))
        assertEquals(listOf(1 to FieldKind.USERNAME, 2 to FieldKind.PASSWORD, 3 to FieldKind.OTP), kinds(f))
    }

    @Test
    fun hintsWinOverWords() {
        val root = FakeNode(children = listOf(
            FakeNode(id = 1, autofillHints = listOf("emailAddress"), hint = "Password"),
            FakeNode(id = 2, autofillHints = listOf("smsOTPCode"), inputType = password),
            FakeNode(id = 3, autofillHints = listOf("newPassword")),
        ))
        val f = FormParser.parse("a.b", listOf(root))
        assertEquals(listOf(1 to FieldKind.USERNAME, 2 to FieldKind.OTP, 3 to FieldKind.NEW_PASSWORD), kinds(f))
        assertTrue(f.isNewPassword)
    }

    @Test
    fun webFormWithDomainAndHtmlAttributes() {
        val web = FakeNode(webDomain = "nid.naver.com", webScheme = "https", children = listOf(
            FakeNode(id = "u", htmlTag = "input", htmlAttributes = mapOf("type" to "text", "name" to "id")),
            FakeNode(id = "p", htmlTag = "input", htmlAttributes = mapOf("type" to "password", "name" to "pw")),
            FakeNode(id = "s", htmlTag = "input", htmlAttributes = mapOf("type" to "search", "placeholder" to "검색")),
            FakeNode(id = "h", htmlTag = "input", htmlAttributes = mapOf("type" to "hidden", "name" to "token")),
        ))
        val f = FormParser.parse("com.android.chrome", listOf(FakeNode(children = listOf(web))))
        assertEquals("nid.naver.com", f.webDomain)
        assertEquals("https://nid.naver.com", f.webUrl)
        assertEquals(listOf("u" to FieldKind.USERNAME, "p" to FieldKind.PASSWORD), kinds(f))
    }

    @Test
    fun usernameFallsBackToTheFieldBeforeThePassword() {
        val root = FakeNode(children = listOf(
            FakeNode(id = 1, inputType = text, hint = "휴대폰"),
            FakeNode(id = 2, inputType = password),
        ))
        val f = FormParser.parse("a.b", listOf(root))
        assertEquals(listOf(1 to FieldKind.USERNAME, 2 to FieldKind.PASSWORD), kinds(f))
    }

    @Test
    fun oneTimePasswordIsNotAPassword() {
        val root = FakeNode(children = listOf(FakeNode(id = 1, inputType = password, hint = "일회용 비밀번호")))
        assertEquals(listOf(1 to FieldKind.OTP), kinds(FormParser.parse("a.b", listOf(root))))
    }

    @Test
    fun hiddenAndNonTextNodesAreSkipped() {
        val root = FakeNode(children = listOf(
            FakeNode(id = 1, inputType = password, isVisible = false),
            FakeNode(text = "Sign in"),
        ))
        val f = FormParser.parse("a.b", listOf(root))
        assertTrue(f.isEmpty)
        assertNull(f.webDomain)
    }

    @Test
    fun valuesAreReadForSaving() {
        val root = FakeNode(children = listOf(
            FakeNode(id = 1, autofillHints = listOf("username"), value = "kim"),
            FakeNode(id = 2, inputType = password, value = "s3cret"),
        ))
        val f = FormParser.parse("a.b", listOf(root))
        assertEquals("kim", f.usernames.single().value)
        assertEquals("s3cret", f.passwords.single().value)
    }
}
