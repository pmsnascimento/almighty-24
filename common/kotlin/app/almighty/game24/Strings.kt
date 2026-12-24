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

    /** The languages the player can pick, after "Automatic": code and name in that language. */
    val LANGS = listOf("pt" to "Português", "en" to "English", "es" to "Español", "fr" to "Français")

    /** [setting]: 0 follow the system, then the languages of [LANGS] from 1. Returns the language code. */
    fun language(setting: Int, systemLanguage: String = java.util.Locale.getDefault().language): String =
        LANGS.getOrNull(setting - 1)?.first ?: if (LANGS.any { it.first == systemLanguage }) systemLanguage else "en"

    /** Reads the phrases of a language from `phrases/<lang>.json` (the same texts as in its language pack). */
    fun phrases(lang: String): Map<app.almighty.game24.engine.Cat, app.almighty.game24.engine.Pack>? {
        val stream = Strings::class.java.getResourceAsStream("/phrases/$lang.json") ?: return null
        val json = JSONObject(stream.bufferedReader(Charsets.UTF_8).use { it.readText() })
        fun list(o: JSONObject, k: String) = o.optJSONArray(k)?.let { a -> List(a.length()) { a.getString(it) } } ?: emptyList()
        return app.almighty.game24.engine.Cat.values().mapNotNull { cat ->
            val o = json.optJSONObject(cat.name.lowercase()) ?: return@mapNotNull null
            cat to app.almighty.game24.engine.Pack(list(o, "openers"), list(o, "middles"), list(o, "closers"))
        }.toMap()
    }
}

/** Texts for one language, with English as the fallback. */
class Texts(val lang: String) {
    init { app.almighty.game24.engine.Phrases.loader = { Strings.phrases(it) } }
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
