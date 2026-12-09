package dev.presto.autofill

import android.app.Activity
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import com.google.android.material.button.MaterialButton
import com.google.android.material.textfield.TextInputEditText
import com.google.android.material.textfield.TextInputLayout

data class Row(
    val key: String,
    val title: String,
    val subtitle: String,
    val badge: String? = null,
    val code: String? = null,
    val icon: Int? = null,
    val codeLeft: Float? = null,
)

data class RowSection(val title: String, val rows: List<Row>, val empty: Pair<String, String?>? = null)

class PrestoSheet(private val activity: Activity, private val onCancel: () -> Unit) {
    private val ctx = activity
    private val content = FrameLayout(ctx).apply { isFocusableInTouchMode = true; if (android.os.Build.VERSION.SDK_INT >= 26) defaultFocusHighlightEnabled = false }
    private var errorView: TextView? = null
    private var busyButton: MaterialButton? = null
    private var busyLabel: CharSequence? = null

    fun color(id: Int) = ContextCompat.getColor(ctx, id)
    private fun dp(v: Int) = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v.toFloat(), ctx.resources.displayMetrics).toInt()
    private fun str(id: Int, vararg a: Any) = ctx.getString(id, *a)

    fun install() {
        val root = FrameLayout(ctx).apply {
            setBackgroundColor(color(R.color.presto_scrim))
            setOnClickListener { onCancel() }
            isFocusable = false
            if (android.os.Build.VERSION.SDK_INT >= 26) defaultFocusHighlightEnabled = false
        }
        val sheet = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            background = GradientDrawable().apply {
                setColor(color(R.color.presto_sheet))
                cornerRadii = floatArrayOf(dp(24).toFloat(), dp(24).toFloat(), dp(24).toFloat(), dp(24).toFloat(), 0f, 0f, 0f, 0f)
            }
            isClickable = true
            isFocusable = false
            if (android.os.Build.VERSION.SDK_INT >= 26) defaultFocusHighlightEnabled = false
        }
        sheet.addView(topBar())
        sheet.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        val height = (ctx.resources.displayMetrics.heightPixels * 0.82).toInt()
        root.addView(sheet, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, height, Gravity.BOTTOM))
        ViewCompat.setOnApplyWindowInsetsListener(sheet) { v, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.ime())
            v.setPadding(0, 0, 0, bars.bottom)
            insets
        }
        activity.setContentView(root)
    }

    private fun topBar(): View = FrameLayout(ctx).apply {
        setPadding(dp(8), dp(6), dp(8), dp(6))
        addView(TextView(ctx).apply {
            text = str(R.string.presto_cancel)
            setTextColor(color(R.color.presto_accent))
            textSize = 15f
            setPadding(dp(12), dp(10), dp(12), dp(10))
            contentDescription = str(R.string.presto_cancel)
            setOnClickListener { onCancel() }
            tag = "cancel"
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.START or Gravity.CENTER_VERTICAL))
        addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(mark(20))
            addView(TextView(ctx).apply {
                text = str(R.string.presto_app_name)
                setTextColor(color(R.color.presto_text))
                textSize = 17f
                typeface = medium
                setPadding(dp(8), 0, 0, 0)
            })
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER))
    }

    fun mark(size: Int): View = ImageView(ctx).apply {
        setImageResource(R.drawable.presto_icon)
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size))
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun column(): LinearLayout = LinearLayout(ctx).apply {
        errorView = null
        busyButton = null
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL
        setPadding(dp(24), dp(8), dp(24), dp(24))
    }

    private fun show(view: View, scroll: Boolean = true) {
        content.removeAllViews()
        if (scroll) {
            content.addView(ScrollView(ctx).apply { isFillViewport = true; addView(view) })
        } else {
            content.addView(view)
        }
    }

    private val medium: Typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)

    private fun title(text: String, size: Float = 20f) = TextView(ctx).apply {
        this.text = text
        textSize = size
        typeface = medium
        setTextColor(color(R.color.presto_text))
        gravity = Gravity.CENTER
    }

    private fun body(text: String) = TextView(ctx).apply {
        this.text = text
        textSize = 14f
        setTextColor(color(R.color.presto_text_secondary))
        gravity = Gravity.CENTER
        setPadding(0, dp(4), 0, 0)
    }

    private fun spaced(v: View, top: Int) = v.apply {
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(top) }
    }

    fun primary(text: String, icon: Int? = null, onClick: () -> Unit) = MaterialButton(ctx).apply {
        this.text = text
        textSize = 15f
        typeface = medium
        isAllCaps = false
        minHeight = dp(48)
        cornerRadius = dp(12)
        insetTop = 0
        insetBottom = 0
        backgroundTintList = ColorStateList(
            arrayOf(intArrayOf(android.R.attr.state_pressed), intArrayOf()),
            intArrayOf(color(R.color.presto_fill_pressed), color(R.color.presto_fill)))
        rippleColor = ColorStateList.valueOf(Color.TRANSPARENT)
        setTextColor(color(R.color.presto_on_fill))
        if (icon != null) {
            setIconResource(icon)
            iconTint = ColorStateList.valueOf(color(R.color.presto_on_fill))
            iconGravity = MaterialButton.ICON_GRAVITY_TEXT_START
        }
        setOnClickListener { onClick() }
    }

    fun secondary(text: String, onClick: () -> Unit) = MaterialButton(ctx).apply {
        this.text = text
        textSize = 15f
        typeface = medium
        isAllCaps = false
        minHeight = dp(48)
        cornerRadius = dp(12)
        insetTop = 0
        insetBottom = 0
        backgroundTintList = ColorStateList.valueOf(color(R.color.presto_quiet))
        setTextColor(color(R.color.presto_text))
        setOnClickListener { onClick() }
    }

    private fun errorText() = TextView(ctx).apply {
        textSize = 14f
        setTextColor(color(R.color.presto_danger))
        gravity = Gravity.CENTER
        visibility = View.GONE
        tag = "error"
    }.also { errorView = it }

    fun showUnlock(subtitle: String, biometricReady: Boolean, onBiometric: () -> Unit, onPassword: (String) -> Unit) {
        val col = column()
        col.addView(mark(48).apply { (layoutParams as LinearLayout.LayoutParams).topMargin = dp(32) })
        col.addView(spaced(title(str(R.string.presto_unlock_title)), 20))
        col.addView(body(subtitle))
        lateinit var field: TextInputEditText
        val submit = { onPassword(field.text?.toString().orEmpty()) }
        if (biometricReady) {
            col.addView(spaced(primary(str(R.string.presto_unlock_biometric), R.drawable.presto_ic_fingerprint) { onBiometric() }
                .apply { tag = "unlock-biometric" }, 24))
        }
        val layout = TextInputLayout(ctx, null, com.google.android.material.R.attr.textInputOutlinedStyle).apply {
            hint = str(R.string.presto_unlock_password)
            endIconMode = TextInputLayout.END_ICON_PASSWORD_TOGGLE
            setBoxCornerRadii(dp(12).toFloat(), dp(12).toFloat(), dp(12).toFloat(), dp(12).toFloat())
            boxStrokeColor = color(R.color.presto_focus)
            setBoxBackgroundColor(color(R.color.presto_card))
        }
        field = TextInputEditText(layout.context).apply {
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            typeface = android.graphics.Typeface.DEFAULT
            imeOptions = EditorInfo.IME_ACTION_GO
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
            tag = "password"
            setOnEditorActionListener { _, action, _ -> if (action == EditorInfo.IME_ACTION_GO) { submit(); true } else false }
        }
        layout.addView(field)
        col.addView(spaced(layout, if (biometricReady) 16 else 28))
        val unlock = if (biometricReady) secondary(str(R.string.presto_unlock_button)) { submit() }
        else primary(str(R.string.presto_unlock_button)) { submit() }
        unlock.tag = "unlock"
        col.addView(spaced(unlock, 12))
        busyButton = unlock
        busyLabel = unlock.text
        col.addView(spaced(errorText(), 14))
        show(col)
        passwordField = field
    }

    var passwordField: EditText? = null
        private set

    fun setBusy(busy: Boolean) {
        busyButton?.let {
            it.isEnabled = !busy
            it.text = if (busy) str(R.string.presto_unlock_working) else busyLabel
        }
    }

    fun showError(text: String?) {
        errorView?.apply {
            this.text = text
            visibility = if (text.isNullOrEmpty()) View.GONE else View.VISIBLE
        }
        if (!text.isNullOrEmpty()) passwordField?.setText("")
    }

    fun showBiometricOffer(days: Int, onEnable: () -> Unit, onLater: () -> Unit) {
        val col = column()
        col.addView(ImageView(ctx).apply {
            setImageResource(R.drawable.presto_ic_fingerprint)
            setColorFilter(color(R.color.presto_text_secondary))
            layoutParams = LinearLayout.LayoutParams(dp(52), dp(52)).apply { topMargin = dp(48) }
        })
        col.addView(spaced(title(str(R.string.presto_bio_offer_title)), 18))
        col.addView(body(str(R.string.presto_bio_offer_body, days)))
        col.addView(spaced(primary(str(R.string.presto_bio_enable)) { onEnable() }.apply { tag = "bio-enable" }, 40))
        col.addView(spaced(MaterialButton(ctx, null, com.google.android.material.R.attr.materialButtonOutlinedStyle).apply {
            text = str(R.string.presto_not_now)
            isAllCaps = false
            strokeWidth = 0
            textSize = 15f
            setTextColor(color(R.color.presto_text))
            setOnClickListener { onLater() }
            tag = "bio-later"
        }, 6))
        show(col)
    }

    fun showPicker(query: String, sections: List<RowSection>, onQuery: (String) -> Unit, onPick: (Row) -> Unit) {
        val wrap = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
        val search = EditText(ctx).apply {
            hint = str(R.string.presto_picker_search)
            setText(query)
            textSize = 15f
            setSingleLine()
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
            setTextColor(color(R.color.presto_text))
            setHintTextColor(color(R.color.presto_text_secondary))
            background = GradientDrawable().apply { setColor(color(R.color.presto_quiet)); cornerRadius = dp(10).toFloat() }
            setCompoundDrawablesRelativeWithIntrinsicBounds(ContextCompat.getDrawable(ctx, R.drawable.presto_ic_search)?.mutate()?.apply {
                setTint(color(R.color.presto_text_secondary))
            }, null, null, null)
            compoundDrawablePadding = dp(6)
            setPadding(dp(10), dp(9), dp(12), dp(9))
            tag = "search"
        }
        wrap.addView(search, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            setMargins(dp(16), dp(4), dp(16), dp(8))
        })
        val list = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), 0, dp(16), dp(24)) }
        fun render(secs: List<RowSection>) {
            list.removeAllViews()
            for (s in secs) {
                if (s.rows.isEmpty() && s.empty == null) continue
                list.addView(TextView(ctx).apply {
                    text = s.title
                    textSize = 13f
                    typeface = medium
                    setTextColor(color(R.color.presto_text_secondary))
                    setPadding(dp(4), dp(14), 0, dp(6))
                })
                val card = LinearLayout(ctx).apply {
                    orientation = LinearLayout.VERTICAL
                    background = GradientDrawable().apply { setColor(color(R.color.presto_card)); cornerRadius = dp(12).toFloat() }
                    clipToOutline = true
                }
                if (s.rows.isEmpty()) {
                    val (t, b) = s.empty!!
                    card.addView(LinearLayout(ctx).apply {
                        orientation = LinearLayout.VERTICAL
                        setPadding(dp(16), dp(14), dp(16), dp(14))
                        addView(TextView(ctx).apply { text = t; textSize = 15f; typeface = medium; setTextColor(color(R.color.presto_text)) })
                        if (b != null) addView(TextView(ctx).apply { text = b; textSize = 13f; setTextColor(color(R.color.presto_text_secondary)); setPadding(0, dp(4), 0, 0) })
                    })
                }
                s.rows.forEachIndexed { i, r ->
                    if (i > 0) card.addView(View(ctx).apply { setBackgroundColor(color(R.color.presto_divider)) },
                        LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 1).apply { leftMargin = dp(66) })
                    card.addView(row(r) { onPick(r) })
                }
                list.addView(card)
            }
        }
        render(sections)
        search.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
            override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
            override fun afterTextChanged(s: Editable?) { onQuery(s?.toString().orEmpty()) }
        })
        rerender = { render(it) }
        wrap.addView(ScrollView(ctx).apply { addView(list) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        wrap.addView(errorText().apply { setPadding(dp(16), 0, dp(16), dp(12)) })
        show(wrap, scroll = false)
        hideKeyboard()
    }

    private fun hideKeyboard() {
        val imm = ctx.getSystemService(android.view.inputmethod.InputMethodManager::class.java)
        imm?.hideSoftInputFromWindow(activity.window.decorView.windowToken, 0)
        content.requestFocus()
    }

    var rerender: (List<RowSection>) -> Unit = {}
        private set

    private fun row(r: Row, onClick: () -> Unit): View = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        setPadding(dp(14), dp(9), dp(14), dp(9))
        minimumHeight = dp(56)
        isClickable = true
        isFocusable = true
        val ripple = TypedValue().also { ctx.theme.resolveAttribute(android.R.attr.selectableItemBackground, it, true) }
        foreground = ContextCompat.getDrawable(ctx, ripple.resourceId)
        setOnClickListener { onClick() }
        tag = "item-${r.title}"
        contentDescription = listOfNotNull(r.title, r.subtitle.ifEmpty { null }, r.badge).joinToString(", ")
        addView(monogram(r.title, r.icon))
        addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(12), 0, dp(8), 0)
            addView(TextView(ctx).apply { text = r.title; textSize = 15f; setTextColor(color(R.color.presto_text)); setSingleLine() })
            if (r.subtitle.isNotEmpty()) addView(TextView(ctx).apply {
                text = r.subtitle; textSize = 13f; setTextColor(color(R.color.presto_text_secondary)); setSingleLine()
            })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (r.code != null) {
            addView(TextView(ctx).apply {
                text = r.code
                textSize = 16f
                typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
                setTextColor(color(R.color.presto_text))
            })
            if (r.codeLeft != null) addView(com.google.android.material.progressindicator.CircularProgressIndicator(ctx).apply {
                indicatorSize = dp(16)
                trackThickness = dp(2)
                setIndicatorColor(color(R.color.presto_ok))
                trackColor = color(R.color.presto_quiet)
                max = 1000
                progress = (r.codeLeft.coerceIn(0f, 1f) * 1000).toInt()
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(8) })
        } else if (r.badge != null) {
            addView(TextView(ctx).apply {
                text = r.badge
                textSize = 11f
                setTextColor(color(R.color.presto_text_secondary))
                background = GradientDrawable().apply { setColor(color(R.color.presto_quiet)); cornerRadius = dp(10).toFloat() }
                setPadding(dp(7), dp(2), dp(7), dp(2))
            })
        }
    }

    private fun monogram(title: String, icon: Int?, size: Int = 36): View = FrameLayout(ctx).apply {
        background = GradientDrawable().apply {
            setColor(color(R.color.presto_tile))
            setStroke(1, color(R.color.presto_tile_edge))
            cornerRadius = dp(size).toFloat() * 0.24f
        }
        if (icon != null) {
            addView(ImageView(ctx).apply { setImageResource(icon); setColorFilter(color(R.color.presto_tile_fg)) },
                FrameLayout.LayoutParams(dp(size / 2), dp(size / 2), Gravity.CENTER))
        } else {
            addView(TextView(ctx).apply {
                text = title.trim().take(1).uppercase().ifEmpty { "?" }
                textSize = size * 0.45f
                typeface = medium
                setTextColor(color(R.color.presto_tile_fg))
                gravity = Gravity.CENTER
            }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        }
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size))
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    fun showPasskeySave(
        rpId: String,
        user: String,
        targets: List<Pair<String?, String>>,
        onSave: (String?) -> Unit,
    ) {
        val col = column()
        col.addView(monogram(rpId, R.drawable.presto_ic_passkey, 52).apply {
            (layoutParams as LinearLayout.LayoutParams).topMargin = dp(24)
        })
        col.addView(spaced(title(str(R.string.presto_passkey_save_title, rpId)), 16))
        col.addView(body(str(R.string.presto_passkey_save_body)))
        var chosen = targets.firstOrNull()?.first
        val card = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            background = GradientDrawable().apply { setColor(color(R.color.presto_card)); cornerRadius = dp(12).toFloat() }
        }
        fun line(label: String, value: String, onClick: (() -> Unit)? = null) = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(16), dp(12), dp(16), dp(12))
            minimumHeight = dp(48)
            addView(TextView(ctx).apply { text = label; textSize = 15f; setTextColor(color(R.color.presto_text)) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(TextView(ctx).apply { text = value; textSize = 15f; setTextColor(color(R.color.presto_text_secondary)); tag = "value-$label" })
            if (onClick != null) { isClickable = true; setOnClickListener { onClick() } }
        }
        card.addView(line(str(R.string.presto_passkey_account), user))
        card.addView(View(ctx).apply { setBackgroundColor(color(R.color.presto_divider)) },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 1).apply { leftMargin = dp(16) })
        lateinit var target: View
        target = line(str(R.string.presto_passkey_save_to), targets.firstOrNull()?.second ?: "") {
            val names = targets.map { it.second }.toTypedArray()
            com.google.android.material.dialog.MaterialAlertDialogBuilder(ctx)
                .setTitle(str(R.string.presto_passkey_save_to))
                .setItems(names) { _, i ->
                    chosen = targets[i].first
                    target.findViewWithTag<TextView>("value-${str(R.string.presto_passkey_save_to)}").text = targets[i].second
                }
                .show()
        }
        card.addView(target)
        col.addView(spaced(card, 22))
        col.addView(spaced(errorText(), 12))
        col.addView(spaced(primary(str(R.string.presto_passkey_save)) { onSave(chosen) }.apply { tag = "save-passkey" }, 12))
        show(col)
    }

    fun showMessage(text: String) {
        val col = column()
        col.addView(spaced(body(text).apply { textSize = 16f }, 80))
        show(col)
    }

    fun showWorking() {
        val col = column()
        col.addView(ProgressBar(ctx).apply {
            indeterminateTintList = ColorStateList.valueOf(color(R.color.presto_text_secondary))
            layoutParams = LinearLayout.LayoutParams(dp(40), dp(40)).apply { topMargin = dp(100) }
        })
        show(col)
    }

}
