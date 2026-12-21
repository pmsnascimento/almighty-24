// Update check over the network (the only network use of the app).
package app.almighty.game24

import app.almighty.game24.engine.Updates
import java.net.HttpURLConnection
import java.net.URL

/** Asks the public repository for its latest release. Returns the new version, null if none, or throws on a network error. */
object Updater {
    /** Asks GitHub for the latest release. Returns null when the app is up to date. */
    fun check(current: String): Updates.Info? {
        val c = URL(Updates.API).openConnection() as HttpURLConnection
        try {
            c.connectTimeout = 8000; c.readTimeout = 8000
            c.setRequestProperty("Accept", "application/vnd.github+json")
            if (c.responseCode != 200) throw java.io.IOException("http ${c.responseCode}")
            val body = c.inputStream.use { it.readBytes(256 * 1024 + 1) }
            if (body.size > 256 * 1024) throw java.io.IOException("too big")
            return Updates.parse(String(body, Charsets.UTF_8), current, ".apk")
        } finally { c.disconnect() }
    }

    /** Reads at most [max] bytes, so a huge answer cannot fill the memory. */
    private fun java.io.InputStream.readBytes(max: Int): ByteArray {
        val out = java.io.ByteArrayOutputStream(); val buf = ByteArray(8192); var n = 0
        while (n < max) { val r = read(buf, 0, minOf(buf.size, max - n)); if (r < 0) break; out.write(buf, 0, r); n += r }
        return out.toByteArray()
    }
}
