package io.github.pixmaster.voicedictation

import android.content.Context
import android.content.SharedPreferences
import android.os.LocaleList

class Prefs(context: Context) {
    private val store: SharedPreferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    /** Language of speech. The first choice is remembered: a later change of the phone's language does not affect it. */
    var lang: String
        get() = store.getString("lang", null) ?: systemLang().also { lang = it }
        set(value) = store.edit().putString("lang", value).apply()

    /** Code of the interface language. An empty string means the system language. */
    var uiLang: String
        get() = store.getString("ui_lang", null).orEmpty()
        set(value) = store.edit().putString("ui_lang", value).apply()

    /** The floating button inserts through the clipboard. Otherwise the clipboard keeps what it had. */
    var clipboard: Boolean
        get() = store.getBoolean("clipboard", true)
        set(value) = store.edit().putBoolean("clipboard", value).apply()

    /** End the text with a space, so that the next dictation does not stick to it. */
    var trailingSpace: Boolean
        get() = store.getBoolean("trailing_space", false)
        set(value) = store.edit().putBoolean("trailing_space", value).apply()

    /** Position of the floating button, pixels. */
    var position: Pair<Int, Int>?
        get() = if (store.contains("x")) store.getInt("x", 0) to store.getInt("y", 0) else null
        set(value) {
            val (x, y) = value ?: return
            store.edit().putInt("x", x).putInt("y", y).apply()
        }

    companion object {
        /** Languages of speech. Auto-detection ([AUTO]) confuses similar languages in short phrases, so it comes last. */
        val LANGS = listOf("ru" to "Русский", "en" to "English", "uk" to "Українська", "sk" to "Slovenčina")
        const val AUTO = "auto"

        /** The first of the phone's languages that the model knows, otherwise English. */
        private fun systemLang(): String {
            val phone = LocaleList.getDefault()
            val codes = (0 until phone.size()).map { phone[it].language }
            return codes.firstOrNull { code -> LANGS.any { it.first == code } } ?: "en"
        }
    }
}
