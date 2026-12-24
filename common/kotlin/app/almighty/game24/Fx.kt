package app.almighty.game24

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.sin

/** The three things an effect can draw. Colours are 0xRRGGBB numbers. Positions are in the 100 x 100 drawing space. */
internal interface Pen {
    fun dot(x: Float, y: Float, r: Float, rgb: Int, a: Float)
    fun seg(x1: Float, y1: Float, x2: Float, y2: Float, w: Float, rgb: Int, a: Float)
    fun ring(x: Float, y: Float, r: Float, w: Float, rgb: Int, a: Float)
}

/** Lets an effect draw in a Compose drawing scope. */
internal class ScopePen(private val s: DrawScope) : Pen {
    private fun c(rgb: Int, a: Float) = Color((0xFF000000.toInt() or rgb)).copy(alpha = a.coerceIn(0f, 1f))
    override fun dot(x: Float, y: Float, r: Float, rgb: Int, a: Float) = s.drawCircle(c(rgb, a), r, Offset(x, y))
    override fun seg(x1: Float, y1: Float, x2: Float, y2: Float, w: Float, rgb: Int, a: Float) =
        s.drawLine(c(rgb, a), Offset(x1, y1), Offset(x2, y2), w, StrokeCap.Round)
    override fun ring(x: Float, y: Float, r: Float, w: Float, rgb: Int, a: Float) = s.drawCircle(c(rgb, a), r, Offset(x, y), style = Stroke(w))
}

/**
 * Moving things behind the cockatiel: fireworks, snow, rain, leaves, bubbles and twinkling stars.
 * Every effect is a pure function of the animation time `l` (0 to 1, one loop), so it repeats without a jump.
 * The Windows app has the same code in `windows/src/ui/fx.rs`; both must give the same picture.
 */
internal object Fx {
    private const val TAU = (2.0 * PI).toFloat()

    /** A repeatable number from 0 to 1 for item [i] and purpose [k]. The same in both apps. */
    fun rnd(i: Int, k: Int): Float {
        var h = i * 374761393 + k * 668265263
        h = (h xor (h ushr 13)) * 1274126177
        h = h xor (h ushr 16)
        return (h and 0xFFFF) / 65535f
    }

    private fun fract(x: Float) = x - floor(x)

    /** The effect names that exist. */
    val kinds = setOf("fire", "snow", "rain", "leaves", "bubbles", "stars")

    fun draw(kind: String, l: Float, p: Pen) {
        when (kind) {
            "fire" -> fire(l, p)
            "snow" -> snow(l, p)
            "rain" -> rain(l, p)
            "leaves" -> leaves(l, p)
            "bubbles" -> bubbles(l, p)
            "stars" -> stars(l, p)
        }
    }

    // Three bursts, one after the other: a rocket goes up, then sparks fly out, fall a little and fade.
    private fun fire(l: Float, p: Pen) {
        val xs = floatArrayOf(18f, 84f, 52f); val ys = floatArrayOf(34f, 28f, 14f)
        val cols = intArrayOf(0xFF5C8A, 0xFFD84A, 0x5CC8FF)
        for (b in 0..2) {
            val u = fract(l + b / 3f)
            val cx = xs[b]; val cy = ys[b]
            if (u < 0.22f) {
                val q = u / 0.22f
                val y = 96f + (cy - 96f) * q
                p.seg(cx, y, cx, y + 12f, 1.8f, 0xFFB347, 0.7f)
                p.dot(cx, y, 2.2f, 0xFFE9A8, 1f)
            } else {
                val pq = (u - 0.22f) / 0.78f
                val e = 1f - (1f - pq) * (1f - pq)
                val a = 1f - pq
                for (i in 0 until 14) {
                    val ang = TAU * (i / 14f) + rnd(b, i) * 0.25f
                    val rr = 23f * e * (0.75f + 0.25f * rnd(b, i + 20))
                    val x = cx + cos(ang) * rr
                    val y = cy + sin(ang) * rr + 9f * pq * pq
                    p.seg(x, y, x - cos(ang) * 4.5f * a, y - sin(ang) * 4.5f * a, 1.6f, cols[b], a * 0.7f)
                    p.dot(x, y, 2.5f * (1f - 0.5f * pq), cols[b], a)
                }
                if (pq < 0.12f) p.dot(cx, cy, 4f * (1f - pq / 0.12f), 0xFFFFFF, 0.8f)
            }
        }
    }

    // Flakes fall slowly and sway.
    private fun snow(l: Float, p: Pen) {
        for (i in 0 until 28) {
            val c = 1 + i % 2
            val x = rnd(i, 0) * 100f + 3f * sin(TAU * (c * l + rnd(i, 1)))
            val y = fract(rnd(i, 2) + c * l) * 112f - 6f
            val r = 1.4f + rnd(i, 3) * 1.8f
            p.dot(x, y, r, 0xA9D6F5, 0.9f)
            p.dot(x, y, r * 0.6f, 0xFFFFFF, 1f)
        }
    }

    // A dark cloud drifts at the top, rain falls from it and now and then there is a flash of lightning.
    private fun rain(l: Float, p: Pen) {
        val drift = 4f * sin(TAU * l)
        for (i in 0 until 34) {
            val x = rnd(i, 0) * 100f
            val y = 16f + fract(rnd(i, 1) + 3f * l) * 100f
            p.seg(x, y, x - 2.4f, y + 8f, 1.6f, 0x7FB6E8, 0.9f)
        }
        val cx = floatArrayOf(28f, 40f, 54f, 67f, 36f, 58f, 47f)
        val cy = floatArrayOf(10f, 6f, 8f, 11f, 14f, 15f, 13f)
        val cr = floatArrayOf(9f, 11f, 10f, 9f, 9f, 9f, 10f)
        for (i in 0 until 7) p.dot(cx[i] + drift, cy[i], cr[i], 0x4A5160, 1f)
        p.dot(40f + drift, 4f, 5f, 0x5E6678, 1f)
        if (fract(l * 2f) < 0.07f) {
            p.seg(52f + drift, 20f, 46f + drift, 34f, 2.2f, 0xFFE66B, 1f)
            p.seg(46f + drift, 34f, 53f + drift, 34f, 2.2f, 0xFFE66B, 1f)
            p.seg(53f + drift, 34f, 45f + drift, 52f, 2.2f, 0xFFE66B, 1f)
        }
    }

    // Autumn leaves turn while they fall.
    private fun leaves(l: Float, p: Pen) {
        val cols = intArrayOf(0xE8782A, 0xC8421F, 0xF2B134, 0x9A5B1E)
        for (i in 0 until 16) {
            val c = 1 + i % 2
            val x = rnd(i, 0) * 100f + 7f * sin(TAU * (c * l + rnd(i, 1)))
            val y = fract(rnd(i, 2) + c * l) * 112f - 6f
            val ang = TAU * (rnd(i, 3) + c * l)
            val dx = cos(ang) * 3.2f; val dy = sin(ang) * 3.2f
            p.seg(x - dx, y - dy, x + dx, y + dy, 4.6f, cols[i % 4], 0.95f)
            p.seg(x - dx, y - dy, x + dx, y + dy, 0.9f, 0x6B3A10, 0.8f)
        }
    }

    // Soap bubbles rise and sway.
    private fun bubbles(l: Float, p: Pen) {
        for (i in 0 until 12) {
            val x = 8f + rnd(i, 0) * 84f + 3f * sin(TAU * (l + rnd(i, 1)))
            val y = 108f - fract(rnd(i, 2) + l) * 118f
            val r = 3f + rnd(i, 3) * 4.5f
            p.dot(x, y, r, 0xBFE6FF, 0.25f)
            p.ring(x, y, r, 1f, 0x8FD0FF, 0.9f)
            p.dot(x - r * 0.35f, y - r * 0.35f, r * 0.22f, 0xFFFFFF, 0.9f)
        }
    }

    // Stars that twinkle one after the other.
    private fun stars(l: Float, p: Pen) {
        for (i in 0 until 14) {
            val x = 6f + rnd(i, 0) * 88f
            val y = 6f + rnd(i, 1) * 70f
            val s = 0.5f + 0.5f * sin(TAU * (l * (1 + i % 2) + rnd(i, 2)))
            val size = 2f + 5f * s * (0.6f + 0.4f * rnd(i, 3))
            val a = 0.4f + 0.6f * s
            p.seg(x - size, y, x + size, y, 1.6f, 0xFFD84A, a)
            p.seg(x, y - size, x, y + size, 1.6f, 0xFFD84A, a)
            p.dot(x, y, size * 0.3f, 0xFFFFFF, s)
        }
    }
}
