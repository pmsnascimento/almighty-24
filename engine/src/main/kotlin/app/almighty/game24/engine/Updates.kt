// Pure helpers to check for a new app version from the release data.
package app.almighty.game24.engine

/**
 * Update check helpers. Pure code, no network: the apps fetch the "latest release" JSON of the
 * public repository and pass it here. Only links inside that repository are accepted.
 */
object Updates {
    const val REPO = "pmsnascimento/almighty-24"
    const val API = "https://api.github.com/repos/$REPO/releases/latest"
    const val PAGE = "https://github.com/$REPO/releases/latest"
    const val SOURCE = "https://github.com/$REPO"
    private const val DOWNLOAD = "https://github.com/$REPO/releases/download/"

    /** A newer version. [url] is the file for this platform, or the release page if none was found. */
    data class Info(val version: String, val url: String, val sha256Url: String?, val notes: String = "")

    /** "v0.9.5" or "0.9.5" to [0, 9, 5], or null when it is not a version. */
    fun versionParts(s: String): List<Int>? {
        val parts = s.trim().removePrefix("v").split('.')
        if (parts.size !in 2..4) return null
        return parts.map { it.toIntOrNull() ?: return null }
    }

    /** True when [latest] is a higher version than [current]. */
    fun isNewer(current: String, latest: String): Boolean {
        val a = versionParts(current) ?: return false
        val b = versionParts(latest) ?: return false
        for (i in 0 until maxOf(a.size, b.size)) {
            val x = a.getOrElse(i) { 0 }; val y = b.getOrElse(i) { 0 }
            if (x != y) return y > x
        }
        return false
    }

    /** Reads the release JSON. [suffix] picks the file, for example ".apk" or "-windows.exe". */
    fun parse(json: String, current: String, suffix: String): Info? {
        val tag = Regex("\"tag_name\"\\s*:\\s*\"([^\"]+)\"").find(json)?.groupValues?.get(1) ?: return null
        if (!isNewer(current, tag)) return null
        val urls = Regex("\"browser_download_url\"\\s*:\\s*\"([^\"]+)\"").findAll(json).map { it.groupValues[1] }
            .filter { it.startsWith(DOWNLOAD) && !it.contains("..") }.toList()
        val file = urls.firstOrNull { it.endsWith(suffix) } ?: PAGE
        val body = Regex("\"body\"\\s*:\\s*\"((?:[^\"\\\\]|\\\\.)*)\"").find(json)?.groupValues?.get(1).orEmpty()
        return Info(tag.removePrefix("v"), file, urls.firstOrNull { it.endsWith("SHA256SUMS.txt") }, unescape(body))
    }

    /** Turns the escapes of a JSON string back into text. */
    internal fun unescape(s: String): String {
        val b = StringBuilder()
        var i = 0
        while (i < s.length) {
            val c = s[i]
            if (c == '\\' && i + 1 < s.length) {
                when (val n = s[i + 1]) {
                    'n' -> b.append('\n'); 'r' -> {}; 't' -> b.append(' '); '"' -> b.append('"'); '\\' -> b.append('\\'); '/' -> b.append('/')
                    'u' -> if (i + 5 < s.length) { s.substring(i + 2, i + 6).toIntOrNull(16)?.let { b.append(it.toChar()) }; i += 4 }
                    else -> b.append(n)
                }
                i += 2
            } else { b.append(c); i++ }
        }
        return b.toString()
    }

    /** The short list of what is new, in the player's language: the Portuguese part comes first in the release text, the English part after "English". */
    fun notesFor(info: Info, portuguese: Boolean, maxLines: Int = 6): List<String> {
        val parts = info.notes.split(Regex("\\*\\*English\\*\\*"), limit = 2)
        val text = if (portuguese || parts.size < 2) parts[0] else parts[1]
        return text.lines().map { it.trim().removePrefix("-").trim().replace("**", "") }
            .filter { it.isNotEmpty() && it != "Português" && !it.startsWith("#") }.take(maxLines).map { if (it.length > 140) it.take(137) + "..." else it }
    }

    /** Hours between automatic checks. */
    const val EVERY_HOURS = 24
}
