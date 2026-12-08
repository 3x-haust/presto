package dev.presto.autofill

import android.app.assist.AssistStructure
import android.view.View
import android.view.autofill.AutofillId

class AssistNode(private val n: AssistStructure.ViewNode) : FormNode {
    override val id: AutofillId? get() = n.autofillId
    override val autofillHints: List<String> get() = n.autofillHints?.toList().orEmpty()
    override val inputType: Int get() = n.inputType
    override val htmlTag: String? get() = n.htmlInfo?.tag
    override val htmlAttributes: Map<String, String>
        get() = n.htmlInfo?.attributes?.associate { (it.first ?: "") to (it.second ?: "") }.orEmpty()
    override val hint: String? get() = n.hint
    override val idEntry: String? get() = n.idEntry
    override val text: String? get() = n.text?.toString()
    override val contentDescription: String? get() = n.contentDescription?.toString()
    override val className: String? get() = n.className
    override val isFocused: Boolean get() = n.isFocused
    override val isTextField: Boolean
        get() = n.autofillType == View.AUTOFILL_TYPE_TEXT && n.isEnabled &&
            (htmlTag?.equals("input", true) ?: true)
    override val isVisible: Boolean get() = n.visibility == View.VISIBLE
    override val webDomain: String? get() = n.webDomain
    override val webScheme: String? get() = n.webScheme
    override val value: String? get() = n.autofillValue?.takeIf { it.isText }?.textValue?.toString()
    override val children: List<FormNode> get() = (0 until n.childCount).map { AssistNode(n.getChildAt(it)) }
}

fun AssistStructure.formRoots(): List<FormNode> = (0 until windowNodeCount).map { AssistNode(getWindowNodeAt(it).rootViewNode) }

fun AssistStructure.parse(): ParsedForm = FormParser.parse(activityComponent?.packageName ?: "", formRoots())
