// The cockatiel mascot: animated drawing, moods and small random acts.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin
import kotlin.random.Random

/** How the mascot feels, which decides the small acts she does. */
enum class Mood { Idle, Good, Curious, Cheer }

/** Small random behaviours. One is picked every few seconds, in every mood. */
enum class Act { Smile, Think, Left, Right, Wink, Crest, Hop, Sing, Shake, Hearts, Stars, Dance, Twirl, Nod, Bounce, Giggle, Wow, Nuzzle }

/** Asks the mascot to do one act right now (the id makes every cue new, so the same act can be asked twice). */
data class Cue(val act: Act, val id: Long = System.nanoTime())

/** Acts that last longer, so they get a longer hold. */
private val LONG_ACTS = setOf(Act.Sing, Act.Dance, Act.Twirl, Act.Bounce, Act.Giggle, Act.Hearts, Act.Stars, Act.Nuzzle)

/** The acts she can pick from for a mood. */
private fun actsFor(mood: Mood): List<Act> = when (mood) {
    // Smiles, winks and songs are listed twice, so they come more often.
    // Think is not here: she only thinks when the player takes a long time (the screens send that cue).
    Mood.Idle -> Act.entries - Act.Think + listOf(Act.Smile, Act.Smile, Act.Wink, Act.Sing, Act.Nod, Act.Giggle)
    Mood.Good -> listOf(Act.Smile, Act.Wink, Act.Wink, Act.Crest, Act.Left, Act.Right, Act.Sing, Act.Hearts, Act.Stars, Act.Dance, Act.Twirl, Act.Bounce, Act.Nod, Act.Giggle, Act.Wow)
    Mood.Curious -> listOf(Act.Left, Act.Right, Act.Left, Act.Right, Act.Crest, Act.Smile, Act.Nod, Act.Wow)
    Mood.Cheer -> listOf(Act.Wink, Act.Crest, Act.Sing, Act.Shake, Act.Hearts, Act.Stars, Act.Smile, Act.Dance, Act.Dance, Act.Twirl, Act.Bounce, Act.Bounce, Act.Giggle, Act.Wow)
}

// Shapes are drawn once in a 100 x 100 space and scaled to the size of the mascot.
private val CREST = Path().apply {
    moveTo(40f, 36f); quadraticTo(34f, 14f, 40f, 3f); quadraticTo(48f, 18f, 50f, 34f); close()
    moveTo(50f, 34f); quadraticTo(48f, 10f, 56f, 0f); quadraticTo(62f, 14f, 58f, 34f); close()
    moveTo(58f, 34f); quadraticTo(62f, 18f, 74f, 12f); quadraticTo(74f, 28f, 66f, 38f); close()
}
private val BEAK = Path().apply {
    moveTo(43f, 62f); quadraticTo(50f, 57f, 57f, 62f); quadraticTo(55f, 71f, 50f, 74f); quadraticTo(45f, 71f, 43f, 62f); close()
}
private val CREST_PIVOT = Offset(50f, 40f)

/**
 * Mascot drawn with shapes. It always moves: it breathes, blinks and sways its crest, and every
 * few seconds it does a small random act (smile, think, look around, wink, sing). The acts keep
 * running while she reacts. Good: a happy hop. Curious: a gentle head tilt, never sad. Cheer: jumps.
 * [pulse] restarts the one-shot hop. [lively] false draws a still picture (used in lists).
 * [fixedAct] shows one act at full strength (used by screenshot tests).
 */
@Composable
fun Mascot(
    size: Dp, mood: Mood = Mood.Idle, pulse: Int = 0, modifier: Modifier = Modifier,
    skin: Skin = LocalSkin.current, lively: Boolean = true, fixedAct: Act? = null, cue: Cue? = null,
    /** What to show on her: head, face, neck, wing. Null is what she wears now. */
    dress: IntArray? = null,
) {
    val hop = remember { Animatable(0f) }
    val act = remember { Animatable(if (fixedAct != null) 1f else 0f) }
    var current by remember { mutableStateOf(fixedAct ?: Act.Smile) }
    val moodNow by rememberUpdatedState(mood)
    val sub = C.sub
    LaunchedEffect(pulse, mood) {
        if (mood == Mood.Good) { hop.snapTo(0f); hop.animateTo(1f, tween(520, easing = LinearEasing)); hop.snapTo(0f) }
    }
    val cues = remember { Channel<Act>(Channel.CONFLATED) }
    LaunchedEffect(cue) { cue?.let { cues.trySend(it.act) } }
    if (lively && fixedAct == null) LaunchedEffect(Unit) {
        // One loop does every act. A cue from outside jumps the queue, so a reaction starts at once.
        var next: Act? = null
        while (true) {
            val forced = next ?: withTimeoutOrNull(Random.nextLong(1000, 2400)) { cues.receive() }
            next = null
            // Acts with a sound (and the music notes) are not picked too often: she is lively, not noisy.
            var a = forced ?: actsFor(moodNow).random()
            if (forced == null && Sounds.hasVoice(a) && !Sounds.singReady()) a = actsFor(moodNow).filter { !Sounds.hasVoice(it) }.random()
            current = a
            if (forced == null) Sounds.actSound(a)
            act.animateTo(1f, tween(if (forced != null) 220 else 420))
            next = withTimeoutOrNull(if (a in LONG_ACTS) Random.nextLong(1500, 2300) else Random.nextLong(450, 1100)) { cues.receive() }
            act.animateTo(0f, tween(if (next != null) 160 else 420))
        }
    }
    // These values are read only while drawing, so a frame never recomposes anything.
    val inf = if (lively) rememberInfiniteTransition(label = "loop") else null
    val cheer = inf?.animateFloat(0f, 1f, infiniteRepeatable(tween(420, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "c")
    val loop = inf?.animateFloat(0f, 1f, infiniteRepeatable(tween(3600, easing = LinearEasing)), label = "l")
    val tilt by animateFloatAsState(if (mood == Mood.Curious) 12f else 0f, tween(300), label = "t")

    // How high she is above the ground, from 0 to about 0.25 (the graphics layer writes it, the shadow reads it).
    val lift = remember { FloatArray(1) }
    Box(modifier.size(size)) {
    // A soft shadow on the ground gives her volume when she jumps: it gets smaller and fainter the higher she is.
    if (lively && fixedAct == null) Canvas(Modifier.fillMaxSize()) {
        loop?.value
        val h = lift[0].coerceIn(0f, 0.3f)
        val k = 1f - h * 2.6f
        drawOval(Color.Black.copy(alpha = 0.16f * k), Offset(this.size.width * (0.5f - 0.3f * k), this.size.height * 0.955f), Size(this.size.width * 0.6f * k, this.size.height * 0.07f * k))
    }
    Canvas(
        Modifier.fillMaxSize().graphicsLayer {
            val s = this.size.height
            val l = loop?.value ?: if (fixedAct != null) 0.32f else 0f
            val a = act.value
            val c = cheer?.value ?: 0f
            var dy = sin(l * 2f * PI.toFloat()) * 0.012f * s
            var rot = tilt + sin(l * 2f * PI.toFloat()) * 1.2f
            var dx = 0f
            var sx = 1f
            when (mood) {
                Mood.Good -> dy -= sin(hop.value * PI.toFloat()) * 0.16f * s
                Mood.Cheer -> { dy -= c * 0.2f * s; rot = (c - 0.5f) * 18f }
                else -> {}
            }
            when (current) {
                Act.Hop -> dy -= abs(sin(l * 8f * PI.toFloat())) * 0.1f * s * a
                Act.Think -> rot += 7f * a
                Act.Wink -> rot += 6f * a
                Act.Smile -> dy -= sin(l * 6f * PI.toFloat()).let { it * it } * 0.015f * s * a
                Act.Sing -> rot += sin(l * 6f * PI.toFloat()) * 4f * a
                Act.Left -> rot -= 6f * a
                Act.Right -> rot += 6f * a
                Act.Shake -> rot += sin(l * 20f * PI.toFloat()) * 6f * a
                Act.Dance -> { rot += sin(l * 14f * PI.toFloat()) * 9f * a; dy -= abs(sin(l * 7f * PI.toFloat())) * 0.08f * s * a; dx = sin(l * 7f * PI.toFloat()) * 0.06f * s * a }
                // Twirl: she turns her head and face from side to side (see draw) and hops a little.
                Act.Twirl -> dy -= abs(sin(l * 6f * PI.toFloat())) * 0.07f * s * a
                Act.Nod -> dy += sin(l * 12f * PI.toFloat()) * 0.045f * s * a
                Act.Bounce -> dy -= abs(sin(l * 10f * PI.toFloat())) * 0.15f * s * a
                Act.Giggle -> { rot += sin(l * 30f * PI.toFloat()) * 5f * a; dy -= abs(sin(l * 15f * PI.toFloat())) * 0.02f * s * a }
                Act.Wow -> dy -= 0.05f * s * a
                Act.Nuzzle -> { rot += 9f * a + sin(l * 8f * PI.toFloat()) * 2f * a; dx = 0.03f * s * a }
                else -> {}
            }
            // Squash and stretch: she gets a little taller and thinner in the air, so a jump has weight.
            val air = (-dy / s).coerceAtLeast(0f)
            lift[0] = air
            transformOrigin = TransformOrigin(0.5f, 1f)
            translationX = dx
            scaleX = sx * (1f - 0.2f * air)
            scaleY = 1f + 0.35f * air
            translationY = dy
            rotationZ = rot
        },
    ) {
        val showAcc = (dress ?: Look.outfit(skin.id)).takeIf { size.value >= 60f } ?: NO_DRESS
        draw(skin, mood, current, act.value, loop?.value ?: if (fixedAct != null) 0.32f else 0f, sub, Look.male, showAcc)
    }
    }
}

/** 0 to 1 to 0: quick grow-in, long hold, soft fade-out. Used by the floating notes, hearts and stars. */
private fun fluid(ph: Float): Float = when {
    ph < 0.2f -> ph / 0.2f
    ph < 0.65f -> 1f
    else -> 1f - (ph - 0.65f) / 0.35f
}

private val SMILING = setOf(Act.Smile, Act.Nuzzle, Act.Giggle, Act.Dance, Act.Bounce, Act.Nod, Act.Twirl)
private val NO_DRESS = IntArray(4)

/** How the cockatiel looks now: boy or girl, and what she wears. Set by the app from the saved progress. */
object Look {
    var male by mutableStateOf(false)
    /** What each cockatiel wears (head, face, neck, wing), by skin id. A new map is set at every change, so drawings update. */
    var outfits by mutableStateOf<Map<String, IntArray>>(emptyMap())
    /** What this cockatiel wears now (nothing when unknown). */
    fun outfit(skin: String): IntArray = outfits[skin] ?: NO_DRESS
}

private val HEARTS = setOf(Act.Hearts, Act.Nuzzle, Act.Giggle)
private val STARS = setOf(Act.Stars, Act.Wow, Act.Twirl, Act.Bounce)

/**
 * Draws the cockatiel in a 100 x 100 space: crest, head, face, beak and what she wears. [loop] is the time
 * inside the act cycle and [a] how strong the act is.
 */
private fun DrawScope.draw(skin: Skin, mood: Mood, cur: Act, a: Float, loop: Float, sub: Color, male: Boolean, dress: IntArray) {
    val happy = mood == Mood.Good || mood == Mood.Cheer
    val blink = loop > 0.86f && loop < 0.9f
    val smile = happy || blink || (cur in SMILING && a > 0.4f) || (loop > 0.30f && loop < 0.44f)
    val winkRight = cur == Act.Wink && a > 0.4f
    val lookX = when (cur) { Act.Left -> -2.5f * a; Act.Right -> 2.5f * a; Act.Think -> 2f * a; else -> 0f }
    val lookY = (if (mood == Mood.Curious) -2f else 0f) + if (cur == Act.Think) -3f * a else 0f
    val sway = sin(loop * 4f * PI.toFloat()) * 3.5f + if (cur == Act.Crest) sin(loop * 12f * PI.toFloat()) * 4f * a else 0f
    val crestScale = 1f + if (cur == Act.Crest) 0.16f * a else if (cur == Act.Wow) 0.28f * a else 0f
    val line = Stroke(width = 2.5f)
    // Turning around: the face slides sideways and narrows, the round head stays, so she keeps her volume.
    val turn = if (cur == Act.Twirl) sin(loop * 6f * PI.toFloat()) * a else 0f

    scale(this.size.width / 100f, Offset.Zero) {
        drawBehind(dress, loop)
        rotate(sway, CREST_PIVOT) {
            scale(1f, crestScale, CREST_PIVOT) {
                drawPath(CREST, skin.crest); drawPath(CREST, skin.outline, style = line)
            }
        }
        drawCircle(skin.head, 38f, Offset(50f, 58f))
        if (skin.mask != null) drawCircle(skin.mask, 27f, Offset(50f, 64f))
        // Soft light from the top left and a little shade at the bottom right give the head a round look.
        drawCircle(
            Brush.radialGradient(0f to Color.White.copy(alpha = 0.30f), 0.5f to Color.Transparent, 1f to Color.Black.copy(alpha = 0.14f), center = Offset(40f, 44f), radius = 62f),
            38f, Offset(50f, 58f),
        )
        drawCircle(skin.outline, 38f, Offset(50f, 58f), style = line)
        withTransform({ translate(turn * 11f, 0f); scale(1f - 0.3f * abs(turn), 1f, Offset(50f, 58f)) }) {
        val puff = if (smile) 1.12f else 1f
        // The cheeks stay inside the outline of the face, also when she smiles and they puff up.
        drawCircle(skin.cheek, 10.5f * puff, Offset(26f, 64f)); drawCircle(skin.cheek, 10.5f * puff, Offset(74f, 64f))
        for (cx in listOf(36f, 64f)) {
            val d = if (cx < 50f) -1f else 1f
            val closed = smile || (winkRight && cx > 50f)
            if (closed) {
                val arc = Path().apply { moveTo(cx - 6.5f, 54f); quadraticTo(cx, if (smile) 44f else 59f, cx + 6.5f, 54f) }
                drawPath(arc, skin.eye, style = Stroke(width = 3.5f, cap = StrokeCap.Round))
            } else {
                val e = Offset(cx + lookX, 52f + lookY)
                val er = 5.5f + if (cur == Act.Wow) 1.6f * a else 0f
                drawCircle(skin.eye, er, e)
                drawCircle(Color.White, 2f, Offset(e.x + 1.5f, e.y - 2f))
            }
            val base = Offset(cx + d * (if (closed) 6f else 5.5f), if (closed) 53f else 50f + lookY)
            // Girls have eyelashes.
            if (!male) for ((dx, dy) in listOf(4f to -3f, 3f to -6f)) {
                drawLine(skin.eye, base, Offset(base.x + d * dx, base.y + dy), strokeWidth = 1.4f, cap = StrokeCap.Round)
            }
        }
        drawPath(BEAK, Pal.Pink); drawPath(BEAK, skin.outline, style = Stroke(width = 2f))
        }
        drawDress(dress, turn)
        if ((cur == Act.Sing || cur == Act.Dance) && a > 0.05f) {
            // The beak opens and notes float up in a gentle wave, each one growing in and fading out.
            drawOval(Color(0xFF8A3B3B), Offset(46.5f, 66.5f), Size(7f, (3f + 4f * abs(sin(loop * 14f * PI.toFloat()))) * a))
            for (i in 0 until 4) {
                val ph = (loop * 2.5f + i * 0.25f) % 1f
                val n = Offset(76f + i * 5f + sin((ph * 2f + i) * PI.toFloat()) * 5f, 44f - ph * 34f)
                val k = fluid(ph) * a
                val col = skin.outline.copy(alpha = k)
                val r = 2.4f + 1.2f * (i % 2)
                drawCircle(col, r * (0.5f + k * 0.5f), n)
                drawLine(col, Offset(n.x + r, n.y), Offset(n.x + r, n.y - 9f), strokeWidth = 1.3f, cap = StrokeCap.Round)
                if (i % 2 == 0) drawLine(col, Offset(n.x + r, n.y - 9f), Offset(n.x + r + 3.5f, n.y - 6f), strokeWidth = 1.3f, cap = StrokeCap.Round)
            }
        }
        if (cur == Act.Think && a > 0.05f) {
            // Thought bubbles grow and drift up and to the right, one after the other.
            for (i in 0 until 3) {
                val ph = (loop * 2f + i * 0.3f) % 1f
                val base = listOf(1.8f, 2.6f, 3.8f)[i]
                val p = Offset(78f + i * 7f + sin((ph + i) * 2f * PI.toFloat()) * 2f, 40f - i * 9f - ph * 4f)
                val k = a * (0.55f + 0.45f * sin(ph * PI.toFloat()))
                drawCircle(sub.copy(alpha = k), base * (0.8f + 0.4f * sin(ph * PI.toFloat())), p)
            }
        }
        if (cur in HEARTS || cur in STARS) {
            for (i in 0 until 4) {
                val ph = (loop * 2.2f + i * 0.25f) % 1f
                val c = Offset(24f + i * 17f + sin((ph * 2f + i) * PI.toFloat()) * 4f, 30f - ph * 26f)
                val k = fluid(ph) * a
                if (cur in HEARTS) {
                    val r = 3f + 1.5f * (i % 2)
                    val heart = Path().apply {
                        moveTo(c.x, c.y + r)
                        cubicTo(c.x - r * 1.8f, c.y - r * 0.2f, c.x - r * 0.9f, c.y - r * 1.5f, c.x, c.y - r * 0.5f)
                        cubicTo(c.x + r * 0.9f, c.y - r * 1.5f, c.x + r * 1.8f, c.y - r * 0.2f, c.x, c.y + r)
                    }
                    drawPath(heart, Pal.Pink.copy(alpha = k))
                } else {
                    val r = (2f + 2f * (i % 2)) * (0.5f + k * 0.5f)
                    drawLine(Pal.Yellow.copy(alpha = k), Offset(c.x - r, c.y), Offset(c.x + r, c.y), strokeWidth = 1.4f, cap = StrokeCap.Round)
                    drawLine(Pal.Yellow.copy(alpha = k), Offset(c.x, c.y - r), Offset(c.x, c.y + r), strokeWidth = 1.4f, cap = StrokeCap.Round)
                }
            }
        }
        if (cur == Act.Wink && a > 0.4f) {
            // A little twinkle by the winking eye.
            val k = ((a - 0.4f) / 0.6f)
            val c = Offset(76f, 42f - 2f * k)
            val r = 4.5f * k
            drawLine(Pal.Yellow, Offset(c.x - r, c.y), Offset(c.x + r, c.y), strokeWidth = 1.5f, cap = StrokeCap.Round)
            drawLine(Pal.Yellow, Offset(c.x, c.y - r), Offset(c.x, c.y + r), strokeWidth = 1.5f, cap = StrokeCap.Round)
        }
        if (skin.metal) {
            for (i in 0 until 3) {
                val ph = (loop + i / 3f) % 1f
                val r = sin(ph * PI.toFloat()) * 4.5f
                val c = when (i) { 0 -> Offset(26f, 36f); 1 -> Offset(78f, 30f); else -> Offset(60f, 84f) }
                drawLine(Color.White, Offset(c.x - r, c.y), Offset(c.x + r, c.y), strokeWidth = 1.2f)
                drawLine(Color.White, Offset(c.x, c.y - r), Offset(c.x, c.y + r), strokeWidth = 1.2f)
            }
        }
    }
}
