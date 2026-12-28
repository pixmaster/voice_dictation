package io.github.pixmaster.voicedictation

import android.content.Context
import android.content.res.Configuration
import java.util.Locale

/** Interface language: the one from the settings, otherwise the system one. */
object UiLang {
    /** Code to name. An empty code means the system language; its name is in the resources. */
    val LANGS = listOf("ru" to "Русский", "en" to "English", "sk" to "Slovenčina")

    /** The same context, but with resources in the interface language. */
    fun wrap(context: Context): Context {
        val lang = Prefs(context).uiLang.ifEmpty { return context }
        return context.createConfigurationContext(Configuration().apply { setLocale(Locale.forLanguageTag(lang)) })
    }
}

/** A string in the interface language. Services outlive a change of the language, so each call looks it up again. */
fun Context.text(id: Int): String = UiLang.wrap(this).getString(id)
