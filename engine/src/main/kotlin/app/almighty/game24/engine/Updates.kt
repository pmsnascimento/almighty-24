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
    data class Info(val version: String, val url: String, val sha256Url: String?)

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
        return Info(tag.removePrefix("v"), file, urls.firstOrNull { it.endsWith("SHA256SUMS.txt") })
    }

    /** Hours between automatic checks. */
    const val EVERY_HOURS = 24
}
