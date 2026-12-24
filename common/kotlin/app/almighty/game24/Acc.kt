// Accessories: reads their drawings from the shared text file and draws them.
package app.almighty.game24

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.unit.Dp
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/** Where an accessory is worn. A cockatiel can wear one thing in each place. */
enum class Slot(val key: String) { Head("slot_head"), Face("slot_face"), Neck("slot_neck"), Wing("slot_wing") }

/** One drawing step of an accessory: a polygon, circle, oval, rectangle or line with its colours. */
internal class AccOp(val lang: String?, val face: Boolean, val behind: Boolean, val fill: Color?, val line: Color?, val lw: Float, val kind: Char, val n: FloatArray)

/** One accessory: its id, where it is worn and the drawing steps. [x0], [y0], [x1], [y1] are its outer box. */
class Acc internal constructor(val id: Int, val slot: Slot, val season: String? = null) {
    internal val ops = ArrayList<AccOp>()
    /** The moving effect drawn behind her (see Fx), if this accessory has one. */
    internal var fx: String? = null
    internal var x0 = 1e9f; internal var y0 = 1e9f; internal var x1 = -1e9f; internal var y1 = -1e9f
}

/**
 * Things the cockatiel can wear. The drawings come from one text file shared with the Windows app
 * (`accessories.txt`), so both apps show exactly the same shapes.
 */
object Accessories {
    /** Reads a colour like "FFAA00" or "80FFAA00" (with alpha). Returns null when it is not a colour. */
    private fun hex(s: String): Color? {
        val v = s.toLongOrNull(16) ?: return null
        return if (s.length == 8) Color(v.toInt()) else Color((0xFF000000 or v).toInt())
    }

    /** Reads a list of numbers separated by commas. */
    private fun nums(s: String): FloatArray = s.split(',').mapNotNull { it.toFloatOrNull() }.toFloatArray()

    /** Reads the accessories text file. Bad lines are skipped, so one mistake never breaks the game. */
    internal fun parse(text: String): List<Acc> {
        val list = ArrayList<Acc>()
        // Each line is a new accessory ("A") or a drawing step: P polygon, C circle, E oval, R rectangle, L line.
        var onlyLang: String? = null
        for (raw in text.lines()) {
            val t = raw.trim().split(Regex("\\s+"))
            // "V es" starts steps that are drawn only in Spanish; "V -" ends them (for flags).
            if (t.size == 2 && t[0] == "V") { onlyLang = if (t[1] == "-") null else t[1]; continue }
            if (t.size < 3) continue
            if (t[0] == "A") {
                onlyLang = null
                val slot = when (t[2]) { "H" -> Slot.Head; "F" -> Slot.Face; "N" -> Slot.Neck; else -> Slot.Wing }
                list += Acc(t[1].toIntOrNull() ?: 0, slot, t.getOrNull(3))
                continue
            }
            val cur = list.lastOrNull() ?: continue
            if (t[0] == "X") { if (t[1] in Fx.kinds) cur.fx = t[1]; continue }
            val face = t[1] == "1"; val behind = t[1] == "2"
            val fill: Color?; val line: Color?; val lw: Float; val n: FloatArray
            if (t[0] == "L") {
                lw = t[3].toFloatOrNull() ?: 1f
                n = nums(t[4]); if (n.size < 4) continue
                fill = null; line = hex(t[2])
            } else {
                fill = if (t[2] == "-") null else hex(t[2])
                if (t[3] == "-") { line = null; lw = 0f } else { val p = t[3].split(':'); line = hex(p[0]); lw = p.getOrNull(1)?.toFloatOrNull() ?: 1f }
                n = if (t[0] == "P") t.drop(4).flatMap { nums(it).toList() }.toFloatArray() else nums(t[4])
                val need = when (t[0]) { "C" -> 3; "E" -> 4; "R" -> 5; "P" -> 6; else -> 99 }
                if (n.size < need) continue
            }
            // Work out the outer box of the step, so the icon can be centred later.
            val pad = lw / 2f
            var a = 0f; var b = 0f; var c = 0f; var d = 0f
            when (t[0]) {
                "P" -> { val xs = n.filterIndexed { i, _ -> i % 2 == 0 }; val ys = n.filterIndexed { i, _ -> i % 2 == 1 }; a = xs.min(); b = ys.min(); c = xs.max(); d = ys.max() }
                "C" -> { a = n[0] - n[2]; b = n[1] - n[2]; c = n[0] + n[2]; d = n[1] + n[2] }
                "E" -> { a = n[0] - n[2]; b = n[1] - n[3]; c = n[0] + n[2]; d = n[1] + n[3] }
                "R" -> { a = n[0]; b = n[1]; c = n[0] + n[2]; d = n[1] + n[3] }
                "L" -> { a = min(n[0], n[2]); b = min(n[1], n[3]); c = max(n[0], n[2]); d = max(n[1], n[3]) }
                else -> continue
            }
            cur.x0 = min(cur.x0, a - pad); cur.y0 = min(cur.y0, b - pad); cur.x1 = max(cur.x1, c + pad); cur.y1 = max(cur.y1, d + pad)
            cur.ops += AccOp(onlyLang, face, behind, fill, line, lw, t[0][0], n)
        }
        return list.filter { it.id > 0 && it.ops.isNotEmpty() }
    }

    /** The language whose flag is drawn (steps marked with a language in the file are drawn only for it). */
    @Volatile var flagLang: String = "pt"

    /** The text file, read once. */
    private val text: String by lazy {
        Accessories::class.java.getResourceAsStream("/accessories.txt")?.bufferedReader(Charsets.UTF_8)?.use { it.readText() } ?: ""
    }

    /** All accessories, read once from the text file on first use. */
    val all: List<Acc> by lazy { parse(text) }
    /** The special times of the year, in the order of the file. */
    val seasons: List<Season> by lazy { Seasons.parse(text) }
    /** Gives today's date. Tests replace it to try other days. */
    var clock: () -> java.time.LocalDate = { java.time.LocalDate.now() }
    /** When true every season counts as open (the unlock-all option of the parents menu, for looking at everything). */
    var showAll = false

    /** How many accessories exist, seasonal ones included. */
    val count: Int get() = all.size
    /** The accessory with this id, or null. */
    fun get(id: Int): Acc? = all.firstOrNull { it.id == id }
    /** The place where this accessory is worn. */
    fun slotOf(id: Int): Slot? = get(id)?.slot
    /** All accessory ids, seasonal ones included. */
    fun ids(): List<Int> = all.map { it.id }
    /** The name of the season of this accessory, or null when it belongs to every day of the year. */
    fun seasonOf(id: Int): String? = get(id)?.season
    /** The number of a season in the file (the wrapping paper of its presents follows it). */
    fun seasonIndex(name: String): Int = seasons.indexOfFirst { it.name == name }
    /** The names of the seasons that are open on [d], in the order of the file. */
    fun activeSeasons(d: java.time.LocalDate = clock()): List<String> = seasons.filter { showAll || it.isActive(d) }.map { it.name }
    /** True when the accessory can be seen today: it has no season, or its season is open. */
    fun isVisible(id: Int, d: java.time.LocalDate = clock()): Boolean { val s = seasonOf(id) ?: return true; return s in activeSeasons(d) }
    /** The ids that can be seen today. */
    fun visibleIds(d: java.time.LocalDate = clock()): List<Int> { val on = activeSeasons(d); return all.filter { it.season == null || it.season in on }.map { it.id } }
    /** The ids of a season, in order. */
    fun idsOfSeason(name: String): List<Int> = all.filter { it.season == name }.map { it.id }
    /** The ids of the accessories for one place that can be seen today (seasonal ones are only in the special page). */
    fun idsOf(slot: Slot): List<Int> = all.filter { it.slot == slot && it.season == null }.map { it.id }
    /**
     * Chooses a present: an accessory that can be seen today and is not owned yet. While a season is open, half of the presents
     * come from it (when something is left there). Returns null when she has everything.
     */
    fun pickGift(owned: (Int) -> Boolean, rnd: kotlin.random.Random = kotlin.random.Random, d: java.time.LocalDate = clock()): Int? {
        val free = visibleIds(d).filter { !owned(it) }
        if (free.isEmpty()) return null
        val seasonal = free.filter { seasonOf(it) != null }
        return if (seasonal.isNotEmpty() && rnd.nextInt(2) == 0) seasonal.random(rnd) else free.random(rnd)
    }
    /** The wrapping paper of a present, made on the spot: a random seed, plus the season of a seasonal accessory (see [Wraps]). */
    fun wrapFor(id: Int, rnd: kotlin.random.Random = kotlin.random.Random): Int =
        Wraps.code(rnd.nextInt(1 shl 22), seasonOf(id)?.let { seasonIndex(it) } ?: -1)
}

/** Draws every step of an accessory. Steps marked as face go through [face], so they can follow the head turn. */
private fun DrawScope.runOps(a: Acc, only: Int = 0, face: (DrawScope.() -> Unit) -> Unit) {
    for (op in a.ops) {
        // only: 0 = every step (icons), 1 = steps in front of her, 2 = steps behind her.
        if (only == 1 && op.behind) continue
        if (only == 2 && !op.behind) continue
        if (op.lang != null && op.lang != Accessories.flagLang) continue
        val draw: DrawScope.() -> Unit = {
            val n = op.n
            val st = Stroke(width = op.lw)
            when (op.kind) {
                'P' -> {
                    val p = Path().apply { moveTo(n[0], n[1]); var i = 2; while (i + 1 < n.size) { lineTo(n[i], n[i + 1]); i += 2 }; close() }
                    op.fill?.let { drawPath(p, it) }; op.line?.let { drawPath(p, it, style = st) }
                }
                'C' -> { op.fill?.let { drawCircle(it, n[2], Offset(n[0], n[1])) }; op.line?.let { drawCircle(it, n[2], Offset(n[0], n[1]), style = st) } }
                'E' -> {
                    op.fill?.let { drawOval(it, Offset(n[0] - n[2], n[1] - n[3]), Size(n[2] * 2, n[3] * 2)) }
                    op.line?.let { drawOval(it, Offset(n[0] - n[2], n[1] - n[3]), Size(n[2] * 2, n[3] * 2), style = st) }
                }
                'R' -> {
                    val r = CornerRadius(n[4], n[4])
                    op.fill?.let { drawRoundRect(it, Offset(n[0], n[1]), Size(n[2], n[3]), r) }
                    op.line?.let { drawRoundRect(it, Offset(n[0], n[1]), Size(n[2], n[3]), r, style = st) }
                }
                'L' -> op.line?.let { drawLine(it, Offset(n[0], n[1]), Offset(n[2], n[3]), strokeWidth = op.lw, cap = StrokeCap.Round) }
            }
        }
        if (op.face) face(draw) else draw()
    }
}

/** Draws what she wears in the 100 x 100 space of the cockatiel. [turn] is how far she turned her face; glasses and masks follow it. */
fun DrawScope.drawDress(dress: IntArray, turn: Float) {
    for (id in dress) {
        if (id <= 0) continue
        val a = Accessories.get(id) ?: continue
        runOps(a, 1) { body -> withTransform({ translate(turn * 11f, 0f); scale(1f - 0.3f * abs(turn), 1f, Offset(50f, 58f)) }) { body() } }
    }
}

/** Draws what happens behind her (fireworks, sparkles, bubbles). It breathes gently with the animation time [loop]. */
fun DrawScope.drawBehind(dress: IntArray, loop: Float) {
    val k = 1f + 0.05f * kotlin.math.sin(loop * 6f * Math.PI.toFloat())
    for (id in dress) {
        if (id <= 0) continue
        val a = Accessories.get(id) ?: continue
        val fx = a.fx
        if (fx != null) { Fx.draw(fx, loop, ScopePen(this)); continue }
        if (a.ops.none { it.behind }) continue
        scale(k, k, Offset(50f, 58f)) { runOps(a, 2) { body -> body() } }
    }
}

/** An accessory alone, big. Used by the wardrobe and the present. */
@Composable
fun AccIcon(id: Int, size: Dp, modifier: Modifier = Modifier) {
    Canvas(modifier.size(size)) {
        val a = Accessories.get(id) ?: return@Canvas
        val bw = a.x1 - a.x0; val bh = a.y1 - a.y0
        val k = this.size.width * 0.92f / max(max(bw, bh), 1f)
        translate(this.size.width / 2f - (a.x0 + bw / 2f) * k, this.size.height / 2f - (a.y0 + bh / 2f) * k) {
            scale(k, k, Offset.Zero) { runOps(a) { body -> body() } }
        }
    }
}

/** An accessory icon drawn inside a drawing scope (used by the present). */
fun DrawScope.drawAccIcon(id: Int, x: Float, y: Float, size: Float) {
    val a = Accessories.get(id) ?: return
    val bw = a.x1 - a.x0; val bh = a.y1 - a.y0
    val k = size * 0.92f / max(max(bw, bh), 1f)
    translate(x + size / 2f - (a.x0 + bw / 2f) * k, y + size / 2f - (a.y0 + bh / 2f) * k) {
        scale(k, k, Offset.Zero) { runOps(a) { body -> body() } }
    }
}
