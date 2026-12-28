package local.voicedictation

import android.content.Context
import android.content.SharedPreferences

class Prefs(context: Context) {
    private val store: SharedPreferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    var lang: String
        get() = store.getString("lang", null) ?: "ru"
        set(value) = store.edit().putString("lang", value).apply()

    /** Code of the interface language. An empty string means the system language. */
    var uiLang: String
        get() = store.getString("ui_lang", null).orEmpty()
        set(value) = store.edit().putString("ui_lang", value).apply()

    /** Position of the floating button, pixels. */
    var position: Pair<Int, Int>?
        get() = if (store.contains("x")) store.getInt("x", 0) to store.getInt("y", 0) else null
        set(value) {
            val (x, y) = value ?: return
            store.edit().putInt("x", x).putInt("y", y).apply()
        }

    companion object {
        /** Languages of speech. Auto-detection ([AUTO]) confuses similar languages in short phrases, so it comes last. */
        val LANGS = listOf("ru" to "Русский", "en" to "English", "uk" to "Українська")
        const val AUTO = "auto"
    }
}
