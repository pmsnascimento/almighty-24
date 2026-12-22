// Layout for wide windows: on a tablet held sideways (or a wide window) the cockatiel goes to one side and the game to the other.
package app.almighty.game24

import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.platform.LocalDensity

/** How the screen is laid out now: [landscape] is a wide window, [mascotLeft] is true for a right-handed player (games and menus on the right). */
class LayoutInfo(val landscape: Boolean, val mascotLeft: Boolean)
val LocalLayout = compositionLocalOf { LayoutInfo(false, true) }

/** What the free side of a wide window shows: a screen's own block, nothing, or (by default) the cockatiel. */
class SideHost {
    var block by mutableStateOf<(@Composable () -> Unit)?>(null)
    var hidden by mutableStateOf(false)
}
val LocalSide = compositionLocalOf { SideHost() }

/** Puts this block (usually the cockatiel and her bubble) in the free side of a wide window. Not used in a narrow one. */
@Composable
fun SideContent(block: @Composable () -> Unit) {
    val host = LocalSide.current
    val current = rememberUpdatedState(block)
    DisposableEffect(Unit) { host.block = { current.value() }; onDispose { host.block = null } }
}

/** This screen has no side area: its content is centred and a bit wider in a wide window. */
@Composable
fun NoSide() {
    val host = LocalSide.current
    DisposableEffect(Unit) { host.hidden = true; onDispose { host.hidden = false } }
}

/** The sizes of "Tamanho" in Settings: small, normal, large, extra large. */
val UI_SIZES = floatArrayOf(0.85f, 1f, 1.15f, 1.3f)

/** A window is wide when it is at least 600 dp across and clearly wider than tall. */
fun isWide(width: androidx.compose.ui.unit.Dp, height: androidx.compose.ui.unit.Dp) = width >= 600.dp && width >= height * 1.25f

/**
 * Keeps a screen at a comfortable width. In a narrow window it is centred. In a wide one the game or menu sits on the
 * side of the hand the player uses (right for right-handed) and the cockatiel on the other side.
 */
@Composable
fun Adaptive(leftHanded: Boolean, content: @Composable () -> Unit) {
    val host = remember { SideHost() }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val wide = isWide(maxWidth, maxHeight)
        val info = LayoutInfo(wide, !leftHanded)
        val showSide = wide && !host.hidden
        val mainW = when { !wide -> minOf(maxWidth, MAX_CONTENT_WIDTH); host.hidden -> minOf(maxWidth, 720.dp); else -> minOf(MAX_CONTENT_WIDTH, maxWidth * 0.5f) }
        CompositionLocalProvider(LocalLayout provides info, LocalSide provides host) {
            Row(Modifier.fillMaxSize()) {
                Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) { if (showSide && info.mascotLeft) SideArea(host) }
                Box(Modifier.width(mainW).fillMaxHeight()) { content() }
                Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) { if (showSide && !info.mascotLeft) SideArea(host) }
            }
        }
    }
}

@Composable
private fun SideArea(host: SideHost) {
    val block = host.block
    if (block != null) block() else DefaultSide()
}

/** The cockatiel on her own, big, for screens that have no block of their own. A tap makes her react. */
@Composable
private fun DefaultSide() {
    var cue by remember { mutableStateOf<Cue?>(null) }
    BoxWithConstraints(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        val s = minOf(maxWidth * 0.8f, maxHeight * 0.55f, 340.dp)
        Mascot(s, cue = cue, modifier = Modifier.clickable(indication = null, interactionSource = remember { MutableInteractionSource() }) {
            cue = Cue(listOf(Act.Wink, Act.Smile, Act.Hop, Act.Giggle, Act.Nod).random()); Sounds.tap()
        })
    }
}

/** Gives every screen the chosen size ("Tamanho" in Settings): everything is drawn a bit smaller or bigger. */
@Composable
fun UiScale(index: Int, content: @Composable () -> Unit) {
    val base = LocalDensity.current
    val k = UI_SIZES[index.coerceIn(0, UI_SIZES.size - 1)]
    CompositionLocalProvider(LocalDensity provides Density(base.density * k, base.fontScale)) { content() }
}
