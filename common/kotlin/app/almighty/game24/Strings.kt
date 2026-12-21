// Texts and languages: loads the text files and finds a text by key.
package app.almighty.game24

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import org.json.JSONObject

/**
 * Texts come from JSON files (`strings/<lang>.json`), so a new language or new texts need no code.
 * A missing key falls back to English, then to the key itself.
 */
object Strings {
    private val cache = HashMap<String, Map<String, String>>()

    /** Reads the texts of one language once and keeps them in memory. */
    @Synchronized
    fun load(lang: String): Map<String, String> = cache.getOrPut(lang) {
        val stream = Strings::class.java.getResourceAsStream("/strings/$lang.json") ?: return@getOrPut emptyMap()
        val json = JSONObject(stream.bufferedReader(Charsets.UTF_8).use { it.readText() })
        json.keys().asSequence().associateWith { json.getString(it) }
    }

    /** [setting]: 0 follow the system, 1 Portuguese (Portugal), 2 English. Returns "pt" or "en". */
    fun language(setting: Int, systemLanguage: String = java.util.Locale.getDefault().language): String =
        when (setting) { 1 -> "pt"; 2 -> "en"; else -> if (systemLanguage == "pt") "pt" else "en" }
}

/** Texts for one language, with English as the fallback. */
class Texts(val lang: String) {
    private val own = Strings.load(lang)
    private val fallback = Strings.load("en")
    /** The text for [key]. Values like %d in the text are filled from [args]. */
    fun get(key: String, vararg args: Any): String {
        val s = own[key] ?: fallback[key] ?: return key
        return if (args.isEmpty()) s else s.format(*args)
    }
}

/** The texts of the current language, for every screen. */
val LocalTexts = compositionLocalOf { Texts("en") }
/** The app version, for the about screen. */
val LocalVersion = compositionLocalOf { "" }

/** False in the Google Play build: Play brings the updates, so the game never looks for a new version itself. */
val LocalUpdates = compositionLocalOf { true }

/** Text for [key] in the current language. */
@Composable
fun tr(key: String, vararg args: Any): String = LocalTexts.current.get(key, *args)
