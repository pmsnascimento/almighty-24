// Shared look of the app: colours, text, buttons, tiles, dialogs, icons and small drawings.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.animation.core.tween
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.text.drawText
import androidx.compose.ui.graphics.drawscope.withTransform
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin

/** Brand colours that do not change with the theme. */
object Pal {
    val Blue = Color(0xFF2F6FED)
    val Yellow = Color(0xFFF7DC4F)
    val Orange = Color(0xFFF2672E)
    val Green = Color(0xFF2FB36D)
    val Brown = Color(0xFF7A5A3A)
    val Pink = Color(0xFFE3A9A0)
    val Eye = Color(0xFF3A1F1E)
    val Seed = Color(0xFFD9A441)
    val SeedShell = Color(0xFFEBDDB8)
    val SeedStripe = Color(0xFF5A4636)
}

/** The colours of one theme (light, dark or AMOLED). */
class Colors(
    val bg: Color, val card: Color, val border: Color, val text: Color, val sub: Color,
    val bubble: Color, val slot: Color, val dark: Boolean,
)

val LightColors = Colors(Color(0xFFFFFFFF), Color(0xFFF1F2F5), Color(0xFFDDE0E6), Color(0xFF1B1E24), Color(0xFF5B6270), Color(0xFFFFF1C2), Color(0xFFE6E8EC), false)
val DarkColors = Colors(Color(0xFF0F1115), Color(0xFF1B1E24), Color(0xFF2A2E37), Color(0xFFE6E8EB), Color(0xFF9AA1AC), Color(0xFF3A3422), Color(0xFF15171C), true)
val AmoledColors = Colors(Color(0xFF000000), Color(0xFF111317), Color(0xFF24272E), Color(0xFFE6E8EB), Color(0xFF9AA1AC), Color(0xFF2A2518), Color(0xFF08090B), true)

val LocalColors = compositionLocalOf { LightColors }
val C: Colors @Composable get() = LocalColors.current

/** Text style used by every label. */
fun txt(size: Int, weight: FontWeight, color: Color, align: TextAlign) =
    TextStyle(fontSize = size.sp, fontWeight = weight, color = color, textAlign = align, fontFamily = FontFamily.SansSerif)

/** Plain text with the app style. The colour defaults to the theme text colour. */
@Composable
fun Label(text: String, size: Int = 16, weight: FontWeight = FontWeight.Normal, color: Color = Color.Unspecified, align: TextAlign = TextAlign.Start, modifier: Modifier = Modifier) =
    BasicText(text, modifier, style = txt(size, weight, if (color == Color.Unspecified) C.text else color, align))

/** Look of a button: main action, quiet action or dangerous action. */
enum class Kind { Primary, Secondary, Danger }

/** Rounded text button for dialogs. Game controls use square tiles instead. */
@Composable
fun Btn(text: String, kind: Kind = Kind.Primary, enabled: Boolean = true, modifier: Modifier = Modifier, size: Int = 17, onClick: () -> Unit) {
    val bg = when (kind) { Kind.Primary -> Pal.Blue; Kind.Danger -> Color(0xFFE5484D); Kind.Secondary -> Color.Transparent }
    val fg = if (kind == Kind.Secondary) C.text else Color.White
    val shape = RoundedCornerShape(24.dp)
    Box(
        modifier.height(56.dp).clip(shape).background(bg)
            .then(if (kind == Kind.Secondary) Modifier.border(BorderStroke(1.dp, C.border), shape) else Modifier)
            .alpha(if (enabled) 1f else 0.4f).clickable(enabled = enabled, role = Role.Button, onClick = onClick).padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) { Label(text, size, FontWeight.SemiBold, fg, TextAlign.Center) }
}

/** Square tile with rounded corners. The same shape is used for cards, operators and actions. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun Tile(
    size: Dp?, modifier: Modifier = Modifier, bg: Color = C.card, borderColor: Color = C.border, borderWidth: Dp = 1.dp,
    enabled: Boolean = true, desc: String? = null, onLongClick: (() -> Unit)? = null, onClick: (() -> Unit)? = null, content: @Composable BoxScope.() -> Unit,
) {
    val shape = RoundedCornerShape(if (size != null) size * 0.22f else 16.dp)
    Box(
        modifier.then(if (size != null) Modifier.size(size) else Modifier.aspectRatio(1f)).clip(shape).background(bg).border(borderWidth, borderColor, shape)
            .alpha(if (enabled) 1f else 0.4f)
            .then(if (onClick != null && onLongClick != null) Modifier.combinedClickable(enabled = enabled, role = Role.Button, onLongClick = onLongClick, onClick = onClick) else if (onClick != null) Modifier.clickable(enabled = enabled, role = Role.Button, onClick = onClick) else Modifier)
            .then(if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier),
        contentAlignment = Alignment.Center, content = content,
    )
}

/** A rounded box that groups related content. */
@Composable
fun Panel(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(28.dp)
    Column(modifier.clip(shape).background(C.card).border(1.dp, C.border, shape).padding(16.dp), content = content)
}

/** A dialog with a close button. Used for questions and small messages. */
@Composable
fun Modal(onDismiss: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    Dialog(onDismissRequest = onDismiss) {
        Box(Modifier.clip(RoundedCornerShape(32.dp)).background(C.bg).border(1.dp, C.border, RoundedCornerShape(32.dp))) {
            Column(
                Modifier.padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp), horizontalAlignment = Alignment.CenterHorizontally, content = content,
            )
            Tile(40.dp, Modifier.align(Alignment.TopEnd).padding(8.dp), desc = "✕", onClick = onDismiss) { Label("✕", 16, FontWeight.SemiBold, C.sub) }
        }
    }
}

/** Opaque full-screen layer for big moments, so nothing moves behind it. */
@Composable
fun FullScreen(content: @Composable ColumnScope.() -> Unit) {
    Dialog(onDismissRequest = {}, properties = DialogProperties(usePlatformDefaultWidth = false, dismissOnBackPress = false, dismissOnClickOutside = false)) {
        Column(
            Modifier.fillMaxSize().background(C.bg).padding(horizontal = 32.dp, vertical = 24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically), horizontalAlignment = Alignment.CenterHorizontally, content = content,
        )
    }
}

/** The title row of a screen, with an optional back button and a small text on the right. */
@Composable
fun TopBar(title: String, onBack: (() -> Unit)?, right: String = "") {
    Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically) {
        if (onBack != null) Tile(48.dp, desc = "‹", onClick = onBack) { Label("‹", 30, FontWeight.SemiBold) }
        Label(title, 22, FontWeight.SemiBold, modifier = Modifier.weight(1f).padding(start = 12.dp))
        Label(right, 14, color = C.sub)
    }
}

/** An egg. [filled] eggs are warm and speckled, empty ones are pale. */
@Composable
fun Egg(modifier: Modifier = Modifier, filled: Boolean, wobble: Float = 0f, shell: Color? = null) {
    Canvas(modifier.graphicsLayer { rotationZ = wobble }) {
        val w = size.width; val h = size.height
        val path = Path().apply {
            moveTo(w * 0.5f, h * 0.04f)
            cubicTo(w * 0.78f, h * 0.04f, w * 0.97f, h * 0.45f, w * 0.97f, h * 0.64f)
            cubicTo(w * 0.97f, h * 0.84f, w * 0.76f, h * 0.96f, w * 0.5f, h * 0.96f)
            cubicTo(w * 0.24f, h * 0.96f, w * 0.03f, h * 0.84f, w * 0.03f, h * 0.64f)
            cubicTo(w * 0.03f, h * 0.45f, w * 0.22f, h * 0.04f, w * 0.5f, h * 0.04f)
            close()
        }
        val base = shell ?: if (filled) Color(0xFFF7E9B0) else Color(0xFFE9EAEE)
        drawPath(path, base)
        drawPath(path, Color(0xFF7A5A3A).copy(alpha = if (filled) 0.9f else 0.35f), style = Stroke(width = w * 0.03f))
    }
}

/** The time in seconds, updated once per frame. Only drawing reads it, so nothing is recomposed. */
@Composable
fun rememberSeconds(): State<Float> {
    val t = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(Unit) { while (true) withFrameNanos { t.floatValue = it / 1_000_000_000f } }
    return t
}

/**
 * An egg wrapped in mystery: a light beige shell with speckles, a glowing question mark and a glint that travels around it.
 * [crack] is 0 to 1: more cracks appear as she is tapped. [time] moves the glint (0 for a still picture in lists).
 */
@Composable
fun EggMystery(modifier: Modifier = Modifier, crack: Float = 0f, wobble: Float = 0f, time: State<Float>? = null) {
    val measurer = androidx.compose.ui.text.rememberTextMeasurer()
    Canvas(modifier.graphicsLayer { rotationZ = wobble }) {
        val w = size.width; val h = size.height
        val tm = time?.value ?: 0f
        val path = Path().apply {
            moveTo(w * 0.5f, h * 0.04f)
            cubicTo(w * 0.78f, h * 0.04f, w * 0.97f, h * 0.45f, w * 0.97f, h * 0.64f)
            cubicTo(w * 0.97f, h * 0.84f, w * 0.76f, h * 0.96f, w * 0.5f, h * 0.96f)
            cubicTo(w * 0.24f, h * 0.96f, w * 0.03f, h * 0.84f, w * 0.03f, h * 0.64f)
            cubicTo(w * 0.03f, h * 0.45f, w * 0.22f, h * 0.04f, w * 0.5f, h * 0.04f)
            close()
        }
        drawPath(path, Color(0xFFF3E8D2))
        drawPath(path, Color(0xFF7A5A3A), style = Stroke(width = w * 0.03f))
        // Light from the top left, shade at the bottom right.
        drawPath(path, androidx.compose.ui.graphics.Brush.radialGradient(0f to Color.White.copy(alpha = 0.45f), 0.5f to Color.Transparent, 1f to Color(0xFF9A7A4A).copy(alpha = 0.22f), center = Offset(w * 0.35f, h * 0.3f), radius = w * 0.9f))
        val spots = listOf(Triple(0.3f, 0.35f, 0.045f), Triple(0.68f, 0.3f, 0.03f), Triple(0.55f, 0.78f, 0.05f), Triple(0.25f, 0.68f, 0.03f), Triple(0.78f, 0.62f, 0.04f), Triple(0.42f, 0.2f, 0.025f))
        for ((i, sp) in spots.withIndex()) {
            val tw = 0.5f + 0.5f * sin(tm * 2f + i * 1.7f)
            drawCircle(Color(0xFFC9A66B).copy(alpha = 0.35f + 0.3f * tw), w * sp.third, Offset(w * sp.first, h * sp.second))
        }
        // The question mark.
        val style = TextStyle(fontSize = (w * 0.5f).toSp(), fontWeight = FontWeight.Bold, color = Color(0xFFD98A2B))
        val r = measurer.measure("?", style)
        drawText(r, topLeft = Offset(w * 0.5f - r.size.width / 2f, h * 0.54f - r.size.height / 2f))
        // A glint travels around the shell.
        val a = tm * 1.3f
        val g = Offset(w * (0.5f + 0.3f * cos(a)), h * (0.5f + 0.34f * sin(a)))
        val k = abs(sin(a))
        drawLine(Color.White.copy(alpha = 0.9f * k), Offset(g.x - w * 0.06f, g.y), Offset(g.x + w * 0.06f, g.y), strokeWidth = w * 0.02f)
        drawLine(Color.White.copy(alpha = 0.9f * k), Offset(g.x, g.y - w * 0.06f), Offset(g.x, g.y + w * 0.06f), strokeWidth = w * 0.02f)
        // Cracks: a zigzag line from the top, with a branch when the egg is nearly open.
        val main = listOf(0.5f to 0.06f, 0.44f to 0.17f, 0.56f to 0.27f, 0.42f to 0.38f, 0.57f to 0.49f, 0.45f to 0.6f, 0.56f to 0.71f, 0.48f to 0.82f)
        val branch = listOf(0.56f to 0.27f, 0.7f to 0.34f, 0.66f to 0.46f, 0.82f to 0.55f, 0.76f to 0.66f)
        // Draws a zigzag line, but only the first [part] (0 to 1) of it, so the crack grows.
        fun line(pts: List<Pair<Float, Float>>, part: Float) {
            val n = pts.size - 1
            val upto = part * n
            for (i in 0 until n) {
                val f = (upto - i).coerceIn(0f, 1f)
                if (f <= 0f) break
                val (p0, p1) = pts[i] to pts[i + 1]
                val e = Offset(p0.first + (p1.first - p0.first) * f, p0.second + (p1.second - p0.second) * f)
                drawLine(Color(0xFF7A5A3A), Offset(w * p0.first, h * p0.second), Offset(w * e.x, h * e.y), strokeWidth = w * 0.035f)
            }
        }
        if (crack > 0f) line(main, (crack * 1.4f).coerceAtMost(1f))
        if (crack > 0.45f) line(branch, ((crack - 0.45f) * 2f).coerceAtMost(1f))
    }
}

/** The moment the egg opens: a flash and shell pieces that fly out, spin and fade. [t] is the time in seconds since it opened. */
@Composable
fun EggBurst(t: State<Float>, modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val ht = t.value
        val dens = density
        val c = Offset(size.width / 2f, size.height / 2f)
        val flash = (1f - ht / 0.35f).coerceAtLeast(0f)
        if (flash > 0f) drawCircle(Color(0xFFFFFADC).copy(alpha = 0.7f * flash), (30f + 140f * ht / 0.35f).dp.toPx(), c)
        for (i in 0 until 9) {
            val a = i * 2f * PI.toFloat() / 9f + 0.3f
            val sp = 120f + 40f * ((i * 7 % 5) / 4f)
            val px = c.x + (cos(a) * sp * ht).dp.toPx()
            val py = c.y + (sin(a) * sp * ht - 80f * ht + 260f * ht * ht).dp.toPx()
            val fade = (1f - ht / 0.7f).coerceIn(0f, 1f)
            val rot = (i * 40f + ht * 500f) * (if (i % 2 == 0) 1f else -1f)
            val shell = Path().apply { moveTo(-9f, -5f); lineTo(0f, -11f); lineTo(9f, -4f); lineTo(4f, 8f); lineTo(-6f, 7f); close() }
            withTransform({ translate(px, py); rotate(rot, Offset.Zero); scale(dens, dens, Offset.Zero) }) {
                drawPath(shell, Color(0xFF3B2F6B).copy(alpha = fade)); drawPath(shell, Color(0xFFFFF3C8).copy(alpha = fade), style = Stroke(width = 1.5f))
            }
        }
    }
}

private val PALETTES = listOf(
    listOf(Pal.Yellow, Pal.Orange, Pal.Blue, Pal.Green, Pal.Pink),
    listOf(Pal.Orange, Pal.Yellow, Pal.Pink, Color(0xFFE5484D)),
    listOf(Pal.Blue, Pal.Green, Color(0xFF56B4E9), Color(0xFF8E5BD6)),
    listOf(Pal.Pink, Color(0xFFF7B6D2), Color(0xFFFFD9A8), Color(0xFFBFE3F5)),
    listOf(Color(0xFFE5484D), Pal.Orange, Pal.Yellow, Pal.Green, Pal.Blue, Color(0xFF8E5BD6)),
    listOf(Pal.Yellow, Color(0xFFFFE680), Color(0xFFF2B600), Pal.Orange),
)
const val SHAPES = 8
const val MOTIONS = 6
/** 8 shapes times 6 movements: 48 different win parties. */
const val CELEBRATIONS = SHAPES * MOTIONS

/** A heart shape with its middle at [c] and size [r]. */
private fun heartPath(c: Offset, r: Float) = Path().apply {
    moveTo(c.x, c.y + r)
    cubicTo(c.x - r * 1.8f, c.y - r * 0.2f, c.x - r * 0.9f, c.y - r * 1.5f, c.x, c.y - r * 0.5f)
    cubicTo(c.x + r * 0.9f, c.y - r * 1.5f, c.x + r * 1.8f, c.y - r * 0.2f, c.x, c.y + r)
}

/** A star with [points] points, turned by [rot] radians. */
private fun DrawScope.star(c: Offset, r: Float, rot: Float, color: Color, points: Int = 4) {
    val p = Path()
    val n = points * 2
    for (i in 0 until n) {
        val rr = if (i % 2 == 0) r else r * 0.42f
        val an = rot + i * PI.toFloat() / points
        val pt = Offset(c.x + cos(an) * rr, c.y + sin(an) * rr)
        if (i == 0) p.moveTo(pt.x, pt.y) else p.lineTo(pt.x, pt.y)
    }
    p.close()
    drawPath(p, color)
}

/** Seeded number from 0 to 1 for item [i], so every item keeps its own place and speed. */
private fun unit(i: Int, k: Int): Float {
    var h = i * 374761393L + k * 668265263L
    h = (h xor (h ushr 13)) * 1274126177L
    h = h xor (h ushr 16)
    return (h and 0xFFFFL).toInt() / 65535f
}

/** One piece of a party: a [shape] (0 to 7) drawn at [c] with size [r]. */
private fun DrawScope.piece(shape: Int, c: Offset, r: Float, rot: Float, color: Color) {
    when (shape) {
        0 -> drawCircle(color, r * 0.6f, c)
        1 -> drawPath(heartPath(c, r * 0.7f), color)
        2 -> star(c, r, rot, color)
        3 -> rotate(rot * 40f, c) {
            drawOval(color, Offset(c.x - r * 0.35f, c.y - r), Size(r * 0.7f, r * 2f))
            drawLine(color.copy(alpha = 0.6f), Offset(c.x, c.y - r), Offset(c.x, c.y + r), strokeWidth = 1.5f)
        }
        4 -> {
            drawLine(Color(0x88888888), Offset(c.x, c.y + r * 1.1f), Offset(c.x + sin(rot) * 4f, c.y + r * 2.4f), strokeWidth = 1.5f)
            drawOval(color, Offset(c.x - r * 0.8f, c.y - r), Size(r * 1.6f, r * 2.1f))
            drawCircle(Color.White.copy(alpha = 0.5f), r * 0.2f, Offset(c.x - r * 0.3f, c.y - r * 0.4f))
        }
        5 -> {
            drawCircle(color, r * 0.4f, Offset(c.x, c.y + r * 0.5f))
            drawLine(color, Offset(c.x + r * 0.4f, c.y + r * 0.5f), Offset(c.x + r * 0.4f, c.y - r), strokeWidth = 2f, cap = StrokeCap.Round)
            drawLine(color, Offset(c.x + r * 0.4f, c.y - r), Offset(c.x + r * 0.9f, c.y - r * 0.5f), strokeWidth = 2f, cap = StrokeCap.Round)
        }
        6 -> {
            for (k in 0 until 5) { val an = rot + k * 2f * PI.toFloat() / 5f; drawCircle(color, r * 0.4f, Offset(c.x + cos(an) * r * 0.55f, c.y + sin(an) * r * 0.55f)) }
            drawCircle(Pal.Yellow, r * 0.3f, c)
        }
        else -> rotate(rot * 30f + 45f, c) { drawRect(color, Offset(c.x - r * 0.55f, c.y - r * 0.55f), Size(r * 1.1f, r * 1.1f)) }
    }
}

/**
 * Win parties: [variant] is one of [CELEBRATIONS]. It picks a shape (confetti, hearts, stars, feathers, balloons,
 * notes, flowers, diamonds), one of six movements (falling, rising, fireworks, ring, slanting rain, fountain)
 * and a set of colours. Only the clock is read while drawing.
 */
@Composable
fun Celebration(variant: Int, modifier: Modifier = Modifier) {
    val t by rememberInfiniteTransition(label = "party").animateFloat(0f, 1f, infiniteRepeatable(tween(3600, easing = LinearEasing)), label = "t")
    val tw = PI.toFloat() * 2f
    val v = variant.mod(CELEBRATIONS)
    val shape = v % SHAPES
    val motion = v / SHAPES
    val pal = PALETTES[(v * 5 / 3) % PALETTES.size]
    Canvas(modifier) {
        val w = size.width; val h = size.height
        val n = if (shape == 4) 10 else 24
        for (i in 0 until n) {
            val ph = (t + unit(i, 1)) % 1f
            val col = pal[i % pal.size]
            val r = 6f + 6f * unit(i, 2)
            val rot = (t * 2f + unit(i, 3)) * tw
            val fade = when (motion) { 2, 5 -> (1f - ph).coerceIn(0f, 1f); else -> 1f }
            val c = when (motion) {
                0 -> Offset(unit(i, 4) * w + sin((ph * 2f + i) * tw) * 14f, ph * (h + 40f) - 20f)
                1 -> Offset(unit(i, 4) * w + sin((ph * 2f + i) * tw) * 14f, h + 20f - ph * (h + 40f))
                2 -> {
                    val b = i % 5
                    val bp = (t * 2f + b * 0.2f + unit(b, 5)) % 1f
                    val e = 1f - (1f - bp) * (1f - bp)
                    val an = (i / 5) * tw / 5f + b
                    Offset(w * (0.15f + 0.7f * unit(b, 6)) + cos(an) * 80f * e, h * (0.2f + 0.45f * unit(b, 7)) + sin(an) * 80f * e + bp * 20f)
                }
                3 -> { val an = (i / n.toFloat() + t) * tw; val rr = h * 0.42f + sin((t * 4f + i) * tw) * 8f; Offset(w / 2f + cos(an) * rr * 1.5f, h / 2f + sin(an) * rr) }
                4 -> Offset((unit(i, 4) * w + ph * w * 0.5f) % w, ph * (h + 20f) - 10f)
                else -> Offset(w / 2f + (unit(i, 4) - 0.5f) * w * 0.9f * ph, h - 4f * ph * (1f - ph) * h * (0.6f + 0.6f * unit(i, 8)))
            }
            val k = if (motion == 2) (1f - ((t * 2f + (i % 5) * 0.2f + unit(i % 5, 5)) % 1f)).coerceIn(0f, 1f) else fade
            piece(shape, c, r, rot, col.copy(alpha = k))
        }
        if (v % 7 == 0) {
            val grow = (t * 1.6f).coerceAtMost(1f)
            for ((k, col) in PALETTES[4].withIndex()) {
                val r = w * 0.46f - k * 11f
                drawArc(col.copy(alpha = 0.7f), 180f, 180f * grow, false, Offset(w / 2f - r, h * 0.78f - r), Size(r * 2f, r * 2f), style = Stroke(width = 11f))
            }
        }
    }
}

/** Falling confetti, the first party. */
@Composable
fun Confetti(modifier: Modifier = Modifier) = Celebration(0, modifier)

/**
 * Speech bubble (with a small tail) or thought bubble (with small circles). By default it points left to the mascot;
 * with [down] it sits above her and the tail (or the circles) point down to her.
 */
@Composable
fun Bubble(text: String, modifier: Modifier = Modifier, thought: Boolean = false, down: Boolean = false) {
    val fill = if (thought) C.card else C.bubble
    val line = C.border
    Box(modifier.padding(bottom = if (down) 24.dp else 0.dp)) { Box(
        Modifier.drawBehind {
            val r = minOf(if (thought) 30.dp.toPx() else 20.dp.toPx(), size.height * 0.45f)
            val d = density
            if (down) {
                val cx = size.width / 2f
                if (thought) {
                    drawCircle(fill, 5f * d, Offset(cx, size.height + 8f * d)); drawCircle(line, 5f * d, Offset(cx, size.height + 8f * d), style = Stroke(1f * d))
                    drawCircle(fill, 3f * d, Offset(cx + 4f * d, size.height + 19f * d)); drawCircle(line, 3f * d, Offset(cx + 4f * d, size.height + 19f * d), style = Stroke(1f * d))
                } else {
                    val tail = Path().apply { moveTo(cx - 10f * d, size.height - 2f * d); lineTo(cx, size.height + 14f * d); lineTo(cx + 10f * d, size.height - 2f * d); close() }
                    drawPath(tail, fill)
                }
            } else if (thought) {
                drawCircle(fill, 5f * d, Offset(-8f * d, size.height * 0.55f)); drawCircle(line, 5f * d, Offset(-8f * d, size.height * 0.55f), style = Stroke(1f * d))
                drawCircle(fill, 3f * d, Offset(-18f * d, size.height * 0.75f)); drawCircle(line, 3f * d, Offset(-18f * d, size.height * 0.75f), style = Stroke(1f * d))
            } else {
                val tail = Path().apply { moveTo(10f * d, size.height * 0.42f); lineTo(-9f * d, size.height * 0.56f); lineTo(10f * d, size.height * 0.68f); close() }
                drawPath(tail, fill)
            }
            drawRoundRect(fill, cornerRadius = androidx.compose.ui.geometry.CornerRadius(r))
            if (thought) drawRoundRect(line, cornerRadius = androidx.compose.ui.geometry.CornerRadius(r), style = Stroke(1f * d))
        }.padding(horizontal = 16.dp, vertical = 12.dp),
    ) { Label(text, 17, FontWeight.SemiBold, if (thought) C.sub else C.text) } }
}

/** The small icons of the game. All are drawn with code, no image files. */
enum class Icon { Undo, Restart, Help, Solution, Settings, Sound, Mute, Egg, Hanger }

/** Draws an icon. When [active], it moves slowly (spins, wiggles or pulses) to look alive. */
@Composable
fun GlyphIcon(icon: Icon, color: Color, modifier: Modifier = Modifier, active: Boolean = true) {
    val t = if (active) rememberInfiniteTransition(label = "icon")
        .animateFloat(0f, 1f, infiniteRepeatable(tween(if (icon == Icon.Settings) 12000 else 2400, easing = LinearEasing)), label = "t") else null
    Canvas(
        modifier.size(28.dp).graphicsLayer {
            val p = t?.value ?: return@graphicsLayer
            val wave = sin(p * 2f * PI.toFloat())
            when (icon) {
                Icon.Sound, Icon.Mute -> {}
                Icon.Egg -> rotationZ = wave * 7f
                Icon.Hanger -> rotationZ = wave * 5f
                Icon.Settings, Icon.Restart -> rotationZ = p * 360f
                Icon.Undo -> translationX = wave * 2.5f * density
                Icon.Help, Icon.Solution -> { val s = 1f + 0.08f * (wave * 0.5f + 0.5f); scaleX = s; scaleY = s }
            }
        },
    ) {
        val w = size.width
        val stroke = Stroke(width = w * 0.11f, cap = StrokeCap.Round)
        // An arc with an arrow head at its end, used for the undo and restart icons.
        fun arc(start: Float, sweep: Float) {
            drawArc(color, start, sweep, false, Offset(w * 0.18f, w * 0.18f), Size(w * 0.64f, w * 0.64f), style = stroke)
            val end = (start + sweep) * PI.toFloat() / 180f
            val c = Offset(w / 2f, w / 2f); val r = w * 0.32f
            val tip = Offset(c.x + r * cos(end), c.y + r * sin(end))
            val dir = if (sweep > 0) Offset(-sin(end), cos(end)) else Offset(sin(end), -cos(end))
            val nrm = Offset(-dir.y, dir.x)
            val head = Path().apply {
                moveTo(tip.x + dir.x * w * 0.16f, tip.y + dir.y * w * 0.16f)
                lineTo(tip.x + nrm.x * w * 0.14f, tip.y + nrm.y * w * 0.14f)
                lineTo(tip.x - nrm.x * w * 0.14f, tip.y - nrm.y * w * 0.14f); close()
            }
            drawPath(head, color)
        }
        when (icon) {
            Icon.Undo -> arc(10f, -250f)
            Icon.Restart -> arc(-70f, 290f)
            Icon.Help -> { drawCircle(color, w * 0.4f, style = stroke); drawCircle(color, w * 0.05f, Offset(w / 2, w * 0.7f)); val q = Path().apply { moveTo(w * 0.38f, w * 0.4f); quadraticTo(w * 0.38f, w * 0.26f, w * 0.5f, w * 0.26f); quadraticTo(w * 0.64f, w * 0.26f, w * 0.62f, w * 0.4f); quadraticTo(w * 0.6f, w * 0.5f, w * 0.5f, w * 0.55f) }; drawPath(q, color, style = Stroke(width = w * 0.09f, cap = StrokeCap.Round)) }
            Icon.Settings -> {
                val c = Offset(w / 2, w / 2)
                drawCircle(color, w * 0.2f, c, style = stroke)
                for (i in 0 until 8) {
                    val a = i * PI.toFloat() / 4f
                    drawLine(color, Offset(c.x + cos(a) * w * 0.3f, c.y + sin(a) * w * 0.3f), Offset(c.x + cos(a) * w * 0.42f, c.y + sin(a) * w * 0.42f), strokeWidth = w * 0.12f, cap = StrokeCap.Round)
                }
            }
            Icon.Sound, Icon.Mute -> {
                val sp = Path().apply { moveTo(w * 0.16f, w * 0.4f); lineTo(w * 0.32f, w * 0.4f); lineTo(w * 0.5f, w * 0.24f); lineTo(w * 0.5f, w * 0.76f); lineTo(w * 0.32f, w * 0.6f); lineTo(w * 0.16f, w * 0.6f); close() }
                drawPath(sp, color)
                if (icon == Icon.Sound) {
                    drawArc(color, -45f, 90f, false, Offset(w * 0.34f, w * 0.34f), Size(w * 0.32f, w * 0.32f), style = stroke)
                    drawArc(color, -45f, 90f, false, Offset(w * 0.22f, w * 0.22f), Size(w * 0.56f, w * 0.56f), style = stroke)
                } else {
                    drawLine(color, Offset(w * 0.62f, w * 0.38f), Offset(w * 0.86f, w * 0.62f), strokeWidth = w * 0.1f, cap = StrokeCap.Round)
                    drawLine(color, Offset(w * 0.86f, w * 0.38f), Offset(w * 0.62f, w * 0.62f), strokeWidth = w * 0.1f, cap = StrokeCap.Round)
                }
            }
            Icon.Egg -> {
                val e = Path().apply {
                    moveTo(w * 0.5f, w * 0.12f)
                    cubicTo(w * 0.76f, w * 0.12f, w * 0.84f, w * 0.46f, w * 0.82f, w * 0.6f)
                    cubicTo(w * 0.8f, w * 0.8f, w * 0.66f, w * 0.9f, w * 0.5f, w * 0.9f)
                    cubicTo(w * 0.34f, w * 0.9f, w * 0.2f, w * 0.8f, w * 0.18f, w * 0.6f)
                    cubicTo(w * 0.16f, w * 0.46f, w * 0.24f, w * 0.12f, w * 0.5f, w * 0.12f)
                    close()
                }
                drawPath(e, color, style = stroke)
                drawLine(color, Offset(w * 0.34f, w * 0.58f), Offset(w * 0.42f, w * 0.5f), strokeWidth = w * 0.07f, cap = StrokeCap.Round)
                drawLine(color, Offset(w * 0.42f, w * 0.5f), Offset(w * 0.52f, w * 0.6f), strokeWidth = w * 0.07f, cap = StrokeCap.Round)
                drawLine(color, Offset(w * 0.52f, w * 0.6f), Offset(w * 0.62f, w * 0.5f), strokeWidth = w * 0.07f, cap = StrokeCap.Round)
            }
            Icon.Hanger -> {
                // A clothes hanger: a hook on top and a triangle under it.
                val hook = Path().apply {
                    moveTo(w * 0.5f, w * 0.44f); lineTo(w * 0.5f, w * 0.34f)
                    cubicTo(w * 0.5f, w * 0.27f, w * 0.66f, w * 0.27f, w * 0.66f, w * 0.17f)
                    cubicTo(w * 0.66f, w * 0.08f, w * 0.52f, w * 0.05f, w * 0.45f, w * 0.13f)
                }
                drawPath(hook, color, style = stroke)
                val tri = Path().apply { moveTo(w * 0.5f, w * 0.44f); lineTo(w * 0.93f, w * 0.74f); lineTo(w * 0.07f, w * 0.74f); close() }
                drawPath(tri, color, style = Stroke(width = w * 0.11f, cap = StrokeCap.Round, join = androidx.compose.ui.graphics.StrokeJoin.Round))
            }
            Icon.Solution -> { drawCircle(color, w * 0.4f, style = stroke); val k = Path().apply { moveTo(w * 0.3f, w * 0.52f); lineTo(w * 0.45f, w * 0.66f); lineTo(w * 0.72f, w * 0.36f) }; drawPath(k, color, style = Stroke(width = w * 0.1f, cap = StrokeCap.Round)) }
        }
    }
}

/** A row of seeds: filled ones are earned. */
@Composable
fun SeedRow(count: Int, total: Int, size: Dp) {
    Row(horizontalArrangement = Arrangement.spacedBy(size * 0.2f)) {
        for (i in 0 until total) Seed(i < count, size)
    }
}

/** A sunflower seed: a pointed oval with dark stripes. Earned seeds are full colour, the others a faint outline. */
@Composable
fun Seed(filled: Boolean, size: Dp) {
    val line = C.border
    Canvas(Modifier.size(size)) {
        val w = this.size.width
        val body = Path().apply {
            moveTo(w * 0.5f, w * 0.04f)
            cubicTo(w * 0.78f, w * 0.26f, w * 0.9f, w * 0.7f, w * 0.56f, w * 0.96f)
            cubicTo(w * 0.28f, w * 0.99f, w * 0.1f, w * 0.62f, w * 0.5f, w * 0.04f)
            close()
        }
        if (filled) {
            drawPath(body, Pal.SeedShell)
            clipPath(body) {
                for (k in listOf(-0.16f, 0f, 0.16f)) {
                    val stripe = Path().apply {
                        moveTo(w * 0.5f, w * 0.06f)
                        quadraticTo(w * (0.5f + k * 3.2f), w * 0.5f, w * (0.53f + k * 0.9f), w * 0.95f)
                    }
                    drawPath(stripe, Pal.SeedStripe, style = Stroke(width = w * 0.075f, cap = StrokeCap.Round))
                }
                drawCircle(Color.White.copy(alpha = 0.35f), w * 0.07f, Offset(w * 0.64f, w * 0.34f))
            }
            drawPath(body, Pal.Brown.copy(alpha = 0.7f), style = Stroke(width = w * 0.04f))
        } else drawPath(body, line, style = Stroke(width = w * 0.07f))
    }
}

/** Pops in with a springy grow and shrinks away softly. Used for the speech and thought bubbles. */
@Composable
fun Pop(visible: Boolean, content: @Composable () -> Unit) {
    val k by animateFloatAsState(if (visible) 1f else 0f, if (visible) spring(dampingRatio = 0.55f, stiffness = 300f) else tween(300), label = "pop")
    if (k > 0.01f) Box(Modifier.graphicsLayer {
        val v = k.coerceAtLeast(0f)
        scaleX = v; scaleY = v; alpha = k.coerceIn(0f, 1f); transformOrigin = TransformOrigin(0f, 0.5f)
    }) { content() }
}


/** A small label at the bottom that tells the player what just happened. It fades after a few seconds. */
object Toast {
    var text by mutableStateOf<String?>(null)
    private var stamp by mutableIntStateOf(0)
    /** Shows a message. A new message restarts the timer. */
    fun show(t: String) { text = t; stamp++ }
    internal val id get() = stamp
}

/** Shows the current [Toast] message at the bottom and hides it after a few seconds. */
@Composable
fun ToastHost() {
    val shown = Toast.text
    var last by remember { mutableStateOf("") }
    if (shown != null) last = shown
    LaunchedEffect(Toast.id) { if (Toast.text != null) { kotlinx.coroutines.delay(3000); Toast.text = null } }
    val k by animateFloatAsState(if (shown != null) 1f else 0f, tween(250), label = "toast")
    if (k > 0.01f) Box(Modifier.fillMaxSize().padding(bottom = 48.dp), contentAlignment = Alignment.BottomCenter) {
        Box(
            Modifier.graphicsLayer { alpha = k; translationY = (1f - k) * 16f * density }
                .clip(RoundedCornerShape(24.dp)).background(Pal.Blue).padding(horizontal = 20.dp, vertical = 11.dp),
        ) { Label(last, 15, FontWeight.SemiBold, Color.White, TextAlign.Center) }
    }
}

/** How long a caption stays: longer texts stay longer. */
internal fun readTime(text: String): Long = (5000 + 110L * text.length).coerceIn(6500L, 13000L)

/** Quiet time after a line has been read, before the next remark of her own (a thought, a nudge) may start. */
internal const val SPEECH_PAUSE_MS = 1_500L

/** Widest the game is drawn (in dp). On a tablet or a wide window the screens stay this wide, in the middle. */
val MAX_CONTENT_WIDTH = 560.dp

/** Keeps a screen at a comfortable width and centres it, so it never stretches across a big display. */
@Composable
fun ContentWidth(content: @Composable () -> Unit) {
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.TopCenter) {
        Box(Modifier.widthIn(max = MAX_CONTENT_WIDTH).fillMaxHeight()) { content() }
    }
}
