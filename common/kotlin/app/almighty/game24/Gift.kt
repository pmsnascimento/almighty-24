// The wrapped present: drawing, opening animation and confetti.
package app.almighty.game24

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.sin
import kotlin.math.truncate

/** Paper, shade and ribbon colours of the gift wraps. The first six are plain; the others are for the seasons, in the order of the accessories file. */
private val WRAPS = listOf(
    Triple(0xFFE5484D, 0xFFB82F36, 0xFFF2C94C), Triple(0xFF2F6FED, 0xFF1F4FC0, 0xFFFFFFFF), Triple(0xFF2FB36D, 0xFF1F8650, 0xFFE5484D),
    Triple(0xFF8E6BE8, 0xFF6B4AC4, 0xFFF9D84A), Triple(0xFFFF8FB8, 0xFFD96392, 0xFFFFFFFF), Triple(0xFFF2801F, 0xFFC66210, 0xFF2F6FED),
    // natal, anonovo, reis, namorados, carnaval, pai, abril, pascoa, mae, santos, verao, halloween, smartinho
    Triple(0xFFC62F3A, 0xFF8F1F29, 0xFF2FB36D), Triple(0xFF1F2F66, 0xFF142048, 0xFFF2C94C), Triple(0xFFF2C94C, 0xFFD9A520, 0xFFE5484D),
    Triple(0xFFFF8FB8, 0xFFD96392, 0xFFE5484D), Triple(0xFF8E4FD6, 0xFF6B3AB0, 0xFFF2C94C), Triple(0xFF2F6FED, 0xFF1F4FC0, 0xFFFFFFFF),
    Triple(0xFFE5484D, 0xFFB82F36, 0xFF2FB36D), Triple(0xFFF9E27A, 0xFFD9BE3A, 0xFFFF8FB8), Triple(0xFFC9A6F2, 0xFF9B79D8, 0xFFFFFFFF),
    Triple(0xFF2FB36D, 0xFF1F8650, 0xFFE5484D), Triple(0xFF3FC3E0, 0xFF2A9AB5, 0xFFF2C94C), Triple(0xFFF2801F, 0xFFC66210, 0xFF2B2B33),
    Triple(0xFFA25C28, 0xFF7A4418, 0xFFF2C94C),
)
/** How many plain wraps there are. Wrap numbers from here on belong to the seasons. */
const val GIFT_WRAPS = 6
/** Which small picture decorates each seasonal wrap: 0 star, 1 heart, 2 dots, 3 egg, 4 pumpkin, 5 sun, 6 flower, 7 leaf, 8 crown. */
private val EMBLEMS = intArrayOf(0, 2, 8, 1, 2, 0, 6, 3, 6, 2, 5, 4, 7)

/** Draws the little picture of a seasonal wrap on the front of the box (the 100 x 100 space of the present). */
private fun DrawScope.emblem(kind: Int, cx: Float, cy: Float, a: Float) {
    val white = Color.White.copy(alpha = a); val dark = Color(0xFF2B2B33).copy(alpha = a)
    fun poly(c: Color, vararg pts: Float) { val p = Path().apply { moveTo(pts[0], pts[1]); var i = 2; while (i + 1 < pts.size) { lineTo(pts[i], pts[i + 1]); i += 2 }; close() }; drawPath(p, c) }
    when (kind) {
        0 -> { val pts = FloatArray(20) { i -> val r = if ((i / 2) % 2 == 0) 9f else 4f; val an = -PI.toFloat() / 2 + (i / 2) * PI.toFloat() / 5; if (i % 2 == 0) cx + r * cos(an) else cy + r * sin(an) }; poly(white, *pts) }
        1 -> { drawCircle(Color(0xFFE5484D).copy(alpha = a), 5f, Offset(cx - 5f, cy - 3f)); drawCircle(Color(0xFFE5484D).copy(alpha = a), 5f, Offset(cx + 5f, cy - 3f)); poly(Color(0xFFE5484D).copy(alpha = a), cx - 9.6f, cy, cx + 9.6f, cy, cx, cy + 11f) }
        2 -> { val cs = listOf(0xFFF2C94C, 0xFFFFFFFF, 0xFFFF8FB8, 0xFF7FD0F0); for (i in 0 until 7) drawCircle(Color(cs[i % 4]).copy(alpha = a), 2.4f, Offset(cx - 12f + i * 4f, cy + (if (i % 2 == 0) -4f else 4f))) }
        3 -> { drawOval(white, Offset(cx - 7f, cy - 9f), Size(14f, 18f)); drawRect(Color(0xFFFF8FB8).copy(alpha = a), Offset(cx - 6.4f, cy - 2f), Size(12.8f, 3f)); drawRect(Color(0xFF7FD0F0).copy(alpha = a), Offset(cx - 6.8f, cy + 4f), Size(13.6f, 3f)) }
        4 -> { drawOval(Color(0xFFF58A2A).copy(alpha = a), Offset(cx - 11f, cy - 8f), Size(22f, 18f)); poly(dark, cx - 7f, cy - 2f, cx - 2f, cy - 2f, cx - 4.5f, cy + 2f); poly(dark, cx + 7f, cy - 2f, cx + 2f, cy - 2f, cx + 4.5f, cy + 2f); poly(dark, cx - 5f, cy + 5f, cx - 2f, cy + 3f, cx + 2f, cy + 5f, cx + 5f, cy + 3f, cx + 4f, cy + 7f, cx - 4f, cy + 7f) }
        5 -> { drawCircle(Color(0xFFFFD84A).copy(alpha = a), 6f, Offset(cx, cy)); for (i in 0 until 8) { val an = i * PI.toFloat() / 4; drawLine(Color(0xFFFFD84A).copy(alpha = a), Offset(cx + 8f * cos(an), cy + 8f * sin(an)), Offset(cx + 12f * cos(an), cy + 12f * sin(an)), 2f) } }
        6 -> { for (i in 0 until 5) { val an = -PI.toFloat() / 2 + i * 2f * PI.toFloat() / 5; drawCircle(white, 4.4f, Offset(cx + 6f * cos(an), cy + 6f * sin(an))) }; drawCircle(Color(0xFFF2C94C).copy(alpha = a), 3.4f, Offset(cx, cy)) }
        7 -> poly(Color(0xFFFFD84A).copy(alpha = a), cx, cy - 11f, cx + 4f, cy - 3f, cx + 10f, cy - 5f, cx + 6f, cy + 3f, cx + 9f, cy + 8f, cx + 1f, cy + 6f, cx, cy + 11f, cx - 1f, cy + 6f, cx - 9f, cy + 8f, cx - 6f, cy + 3f, cx - 10f, cy - 5f, cx - 4f, cy - 3f)
        else -> { poly(white, cx - 11f, cy + 7f, cx - 12f, cy - 7f, cx - 6f, cy - 1f, cx, cy - 9f, cx + 6f, cy - 1f, cx + 12f, cy - 7f, cx + 11f, cy + 7f) }
    }
}

/** Draws a rounded rectangle, with an optional outline. */
private fun rr(x: Float, y: Float, w: Float, h: Float, r: Float, c: Color, d: DrawScope, line: Color? = null) {
    d.drawRoundRect(c, Offset(x, y), Size(w, h), CornerRadius(r, r))
    if (line != null) d.drawRoundRect(line, Offset(x, y), Size(w, h), CornerRadius(r, r), style = Stroke(1.6f))
}

/**
 * A present drawn in the square at (x, y). [shake] is a tilt in degrees, [loose] (0 to 1) how much the bow has come undone,
 * [openT] the seconds since it opened (negative while it is closed). [locked] draws it in grey. Same drawing as the Windows app.
 */
fun DrawScope.drawGift(x: Float, y: Float, size: Float, wrap: Int, shake: Float, loose: Float, openT: Float, locked: Boolean) {
    val (p, s, r) = if (locked) Triple(0xFFC9CED8, 0xFFA9B0BC, 0xFFE3E6EC) else WRAPS[wrap.coerceAtLeast(0) % WRAPS.size]
    val fade = if (openT > 0.9f) (1f - (openT - 0.9f) / 0.5f).coerceIn(0f, 1f) else 1f
    if (fade <= 0f) return
    val outline = Color(0xFF7A5A3A)
    val lf = if (openT >= 0f) ((1f - openT / 0.8f).coerceIn(0f, 1f)) * fade else fade
    // The colour [v] with the given transparency.
    fun col(v: Long, a: Float) = Color(v).copy(alpha = a)
    withTransform({ translate(x, y); rotate(shake, Offset(size / 2f, size * 0.92f)); scale(size / 100f, Offset.Zero) }) {
        drawOval(Color.Black.copy(alpha = 0.14f * fade), Offset(14f, 90f), Size(72f, 8f))
        rr(14f, 46f, 72f, 46f, 4f, col(p, fade), this, outline.copy(alpha = fade))
        rr(14f, 80f, 72f, 12f, 4f, col(s, fade), this)
        rr(44f, 46f, 12f, 46f, 0f, col(r, fade), this)
        if (!locked && wrap >= GIFT_WRAPS) {
            val k = EMBLEMS[(wrap - GIFT_WRAPS) % EMBLEMS.size]
            withTransform({ translate(-20f, 0f) }) { emblem(k, 50f, 62f, fade) }
            withTransform({ translate(20f, 0f) }) { emblem(k, 50f, 62f, fade) }
        }
        if (openT >= 0f) drawOval(Color(0xFF2B2333).copy(alpha = fade), Offset(16f, 43f), Size(68f, 8f))
        withTransform({
            if (openT >= 0f) {
                val k = 1f - exp(-5f * openT)
                translate(34f * k, -(48f * k) + 60f * (openT * 0.5f) * (openT * 0.5f)); rotate(38f * k, Offset(50f, 40f))
            } else translate(0f, -loose * 4f)
        }) {
            rr(10f, 32f, 80f, 16f, 3.5f, col(p, lf), this, outline.copy(alpha = lf))
            rr(10f, 42f, 80f, 6f, 3f, col(s, lf), this)
            rr(44f, 32f, 12f, 16f, 0f, col(r, lf), this)
            val droop = loose * 28f
            for (d in listOf(-1f, 1f)) {
                withTransform({ rotate(d * (-20f + droop), Offset(50f + d * 3f, 32f)) }) {
                    drawOval(col(r, lf), Offset(50f + d * 11f - 11f, 24f), Size(22f, 13f - loose * 3f))
                    drawOval(outline.copy(alpha = lf), Offset(50f + d * 11f - 11f, 24f), Size(22f, 13f - loose * 3f), style = Stroke(1.4f))
                }
            }
            drawCircle(col(r, lf), 4.8f, Offset(50f, 31f)); drawCircle(outline.copy(alpha = lf), 4.8f, Offset(50f, 31f), style = Stroke(1.4f))
        }
    }
}

private val CONFETTI = listOf(0xFFE5484D, 0xFF2F6FED, 0xFFF2C94C, 0xFF2FB36D, 0xFFFF8FB8, 0xFF8E6BE8)

/** Bits of paper flying out of an opened present. [t] is seconds since it opened. */
fun DrawScope.drawGiftConfetti(cx: Float, cy: Float, size: Float, t: Float) {
    if (t < 0f || t > 2.4f) return
    for (i in 0 until 34) {
        // A cheap repeatable "random" number from 0 to 1, so every piece of paper flies the same way each time.
        fun f(k: Float): Float { val v = sin(i * k) * 43758.545f; return abs(v - truncate(v)) }
        val ang = -PI.toFloat() * (0.08f + 0.84f * f(12.9898f))
        val speed = size * (0.9f + 1.6f * f(78.233f))
        val run = (1f - exp(-3.2f * t)) / 3.2f
        val px = cx + cos(ang) * speed * run
        val py = cy + sin(ang) * speed * run + size * 1.1f * t * t
        val a = (1f - (t - 1.5f) / 0.9f).coerceIn(0f, 1f)
        if (a <= 0f) continue
        val r = (2f + 2.6f * f(4.1414f)) * density
        val spin = t * (4f + 10f * f(9.17f)) + i
        withTransform({ translate(px, py); rotate(spin * 57.3f, Offset.Zero) }) {
            drawRoundRect(Color(CONFETTI[i % CONFETTI.size]).copy(alpha = a), Offset(-r, -r * 0.5f), Size(r * 2f, r), CornerRadius(0.5f, 0.5f))
        }
    }
}

/** Soft golden rays turning slowly behind something precious. */
fun DrawScope.drawRays(cx: Float, cy: Float, r: Float, t: Float, alpha: Float) {
    if (alpha <= 0f) return
    for (i in 0 until 14) {
        val a0 = t * 0.5f + i * 2f * PI.toFloat() / 14f
        val a1 = a0 + PI.toFloat() / 14f
        val p = Path().apply { moveTo(cx, cy); lineTo(cx + r * cos(a0), cy + r * sin(a0)); lineTo(cx + r * cos(a1), cy + r * sin(a1)); close() }
        drawPath(p, Color(0xFFFFE07A).copy(alpha = 0.6f * alpha))
    }
}

/**
 * The present from the times table. The player taps it a few times (3 to 6) to unwrap it: it shakes, the bow comes undone,
 * then the lid flies off in a burst of paper and the accessory rises out of the box. It cannot be closed before it is open.
 */
@Composable
fun GiftDialog(id: Int, wrap: Int, need: Int, onOpen: () -> Unit, onWear: () -> Unit, onClose: () -> Unit) {
    val time = rememberSeconds()
    var taps by remember { mutableIntStateOf(0) }
    var tapAt by remember { mutableFloatStateOf(-10f) }
    var openAt by remember { mutableFloatStateOf(-1f) }
    val opened = openAt >= 0f
    val showName by remember { derivedStateOf { opened && time.value - openAt > 0.6f } }
    val showButtons by remember { derivedStateOf { opened && time.value - openAt > 0.9f } }
    val quiet by remember { derivedStateOf { taps == 0 || time.value - tapAt > 2.5f } }
    Dialog(onDismissRequest = { if (opened) onClose() }, properties = DialogProperties(dismissOnBackPress = opened, dismissOnClickOutside = opened)) {
        Box(Modifier.clip(RoundedCornerShape(32.dp)).background(C.bg).border(1.dp, C.border, RoundedCornerShape(32.dp))) {
            // A clear way out as soon as the present is open.
            if (opened) Tile(40.dp, Modifier.align(Alignment.TopEnd).padding(10.dp), desc = tr("close"), onClick = onClose) { Label("✕", 16, FontWeight.SemiBold, C.sub) }
            Column(Modifier.padding(24.dp), verticalArrangement = Arrangement.spacedBy(8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                if (showName) {
                    Label(tr("acc_$id"), 24, FontWeight.Bold, Pal.Blue, TextAlign.Center)
                    Label(tr("acc_say_$id"), 15, color = C.sub, align = TextAlign.Center)
                } else {
                    Label(tr("acc_new"), 22, FontWeight.Bold, align = TextAlign.Center)
                    Label(if (quiet) tr("gift_tap") else tr("gift_t${1 + (taps - 1) % 5}"), 15, color = C.sub, align = TextAlign.Center)
                }
                Canvas(
                    Modifier.size(minOf(250, (LocalConfiguration.current.screenHeightDp - 330).coerceAtLeast(140)).dp).clickable(enabled = !opened, indication = null, interactionSource = remember { androidx.compose.foundation.interaction.MutableInteractionSource() }) {
                        taps++; tapAt = time.value
                        if (taps >= need) { openAt = time.value; Sounds.win(); onOpen() } else Sounds.rustle()
                    },
                ) {
                    val s = size.width
                    val now = time.value
                    val ot = if (opened) now - openAt else -1f
                    val age = now - tapAt
                    val shake = if (taps == 0) sin(now * 3.2f) * 1.6f else sin(age * 38f) * 7.5f * exp(-age * 5.5f) + sin(now * 3.2f)
                    val loose = if (opened) 1f else taps.toFloat() / need
                    if (opened) drawRays(s / 2f, s * 0.41f, s * 0.6f * (1f - exp(-3f * ot)), now, (1f - ot / 2.2f).coerceIn(0f, 1f).coerceAtLeast(0.35f))
                    drawGift(0f, 0f, s, wrap, shake, loose, ot, false)
                    if (opened) {
                        drawGiftConfetti(s / 2f, s * 0.3f, s, ot)
                        val k = (1f - exp(-5f * ot) * cos(9f * ot)).coerceAtLeast(0f)
                        val isz = s * 0.6f * k
                        val cy = s * 0.57f - s * 0.2f * (1f - exp(-4f * ot)) + sin(now * 2.6f) * 3f
                        drawAccIcon(id, s / 2f - isz / 2f, cy - isz / 2f, isz)
                    }
                }
                if (showButtons) {
                    Btn(tr("acc_wear"), modifier = Modifier.fillMaxWidth(), onClick = onWear)
                    Btn(tr("acc_keep"), Kind.Secondary, modifier = Modifier.fillMaxWidth(), onClick = onClose)
                }
            }
        }
    }
}
