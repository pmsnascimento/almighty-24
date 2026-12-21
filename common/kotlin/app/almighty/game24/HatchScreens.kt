// The mystery egg that hatches into a new cockatiel, and the hatched pose.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.foundation.clickable
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.draw.alpha
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.sin
import kotlin.random.Random

/** A mystery egg. Each tap makes it jump and crack a bit more; after 5 to 12 taps it opens and [onOpen] is called. */
@Composable
fun Hatch(skin: Skin, onOpen: () -> Unit, party: Int) {
    val need = remember { Random.nextInt(5, 13) }
    var taps by remember { mutableIntStateOf(0) }
    val now = rememberSeconds()
    var tapAt by remember { mutableFloatStateOf(-10f) }
    var hatchAt by remember { mutableFloatStateOf(-10f) }
    val opened = taps >= need
    val msg = tr(if (taps == 0) "egg_mystery" else "egg_tap")
    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Box(Modifier.fillMaxWidth().height(210.dp), contentAlignment = Alignment.TopCenter) {
            if (!opened) {
                EggMystery(
                    Modifier.padding(top = 22.dp).size(130.dp, 165.dp)
                        .graphicsLayer {
                            val since = now.value - tapAt
                            val jolt = if (since < 0.6f) sin(since * 22f) * 14f * (1f - since / 0.6f) else 0f
                            val sway = sin(now.value * 2.4f) * 3f + sin(now.value * 5.3f) * (1f + 4f * taps / need)
                            rotationZ = sway + jolt
                            translationY = if (since < 0.3f) -sin(since * PI.toFloat() / 0.3f) * 14f * density else 0f
                        }
                        .clickable(interactionSource = remember { androidx.compose.foundation.interaction.MutableInteractionSource() }, indication = null) {
                            taps++; tapAt = now.value
                            // The shell cracks. The bird does not chirp from inside the egg.
                            if (taps >= need) { hatchAt = now.value; onOpen() }
                            Sounds.crack()
                        },
                    crack = taps.toFloat() / need, time = now,
                )
            }
        }
        Label(msg, 24, FontWeight.Bold, align = TextAlign.Center)
    }
}

/** The new cockatiel springs out of the opened egg, with a flash, shell pieces and a party. */
@Composable
fun HatchedPose(skin: Skin, party: Int, hearts: Boolean = false) {
    val start = remember { mutableFloatStateOf(-1f) }
    val now = rememberSeconds()
    val ht = remember { derivedStateOf { if (start.floatValue < 0f) 0f else now.value - start.floatValue } }
    LaunchedEffect(now.value > 0f) { if (now.value > 0f && start.floatValue < 0f) start.floatValue = now.value }
    val cue = remember(hearts) { Cue(if (hearts) Act.Hearts else Act.Hop) }
    Box(Modifier.fillMaxWidth().height(210.dp), contentAlignment = Alignment.BottomCenter) {
        Celebration(party, Modifier.fillMaxWidth().height(200.dp).align(Alignment.TopCenter))
        Mascot(
            150.dp, Mood.Cheer, skin = skin, cue = cue,
            modifier = Modifier.padding(bottom = 20.dp).graphicsLayer {
                val t = ht.value
                val k = if (t <= 0f) 0.01f else (1f - exp(-5f * t) * cos(11f * t)).coerceAtLeast(0.01f)
                transformOrigin = TransformOrigin(0.5f, 1f)
                scaleX = k; scaleY = k
            },
        )
        EggBurst(ht, Modifier.fillMaxSize().graphicsLayer { alpha = if (ht.value < 0.7f) 1f else 0f })
    }
}
