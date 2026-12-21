// Times of the year (Christmas, Carnival, Easter...) when special accessories show up.
package app.almighty.game24

import java.time.LocalDate

/**
 * One special time of the year. It is either a fixed window of dates every year ([fixed], month and day numbers written as month * 100 + day),
 * or a window counted in days from Easter Sunday (Carnival and Easter move every year). Windows open about a month before the date.
 */
class Season internal constructor(val name: String, private val easter: Boolean, private val a: Int, private val b: Int) {
    /** True when [d] is inside the window of this season. */
    fun isActive(d: LocalDate): Boolean {
        if (easter) {
            val e = Seasons.easter(d.year)
            return !d.isBefore(e.plusDays(a.toLong())) && !d.isAfter(e.plusDays(b.toLong()))
        }
        val md = d.monthValue * 100 + d.dayOfMonth
        return if (a <= b) md in a..b else md >= a || md <= b   // a window can cross the new year
    }
}

/** The list of seasons, read from the same text file as the accessories, and the date helpers. */
object Seasons {
    /** Reads the "Z" lines of the accessories file. */
    internal fun parse(text: String): List<Season> = text.lines().mapNotNull { raw ->
        val t = raw.trim().split(Regex("\\s+"))
        if (t.size != 5 || t[0] != "Z") return@mapNotNull null
        fun md(s: String): Int? { val p = s.split('-'); return if (p.size == 2) (p[0].toIntOrNull() ?: return null) * 100 + (p[1].toIntOrNull() ?: return null) else null }
        when (t[2]) {
            "fixed" -> { val a = md(t[3]); val b = md(t[4]); if (a == null || b == null) null else Season(t[1], false, a, b) }
            "easter" -> { val a = t[3].toIntOrNull(); val b = t[4].toIntOrNull(); if (a == null || b == null) null else Season(t[1], true, a, b) }
            else -> null
        }
    }

    /** Easter Sunday of a year (the usual Gregorian calculation). */
    fun easter(year: Int): LocalDate {
        val a = year % 19; val b = year / 100; val c = year % 100
        val d = b / 4; val e = b % 4; val f = (b + 8) / 25; val g = (b - f + 1) / 3
        val h = (19 * a + b - d - g + 15) % 30
        val i = c / 4; val k = c % 4
        val l = (32 + 2 * e + 2 * i - h - k) % 7
        val m = (a + 11 * h + 22 * l) / 451
        val month = (h + l - 7 * m + 114) / 31
        val day = (h + l - 7 * m + 114) % 31 + 1
        return LocalDate.of(year, month, day)
    }
}
