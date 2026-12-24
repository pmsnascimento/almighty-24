// Home screen: the mascot, the main buttons and the update notice.
package app.almighty.game24

import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.animation.core.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.draw.clip
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.coerceAtLeast
import androidx.compose.ui.unit.coerceIn
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import kotlinx.coroutines.delay
import kotlin.random.Random

/** Space between tiles on every screen. */
val GAP = 12.dp

/** The highest world the player has opened. */
fun maxOpenTier(p: Progress) = (Tier.COUNT downTo 1).first { p.worldOpen(it) }

/** Tells what is new in a version and lets the player decide: update now (opens the download) or later. Nothing is downloaded before the tap. */
@Composable
fun UpdateDialog(info: app.almighty.game24.engine.Updates.Info, onUpdate: () -> Unit, onClose: () -> Unit) {
    val lines = app.almighty.game24.engine.Updates.notesFor(info, LocalTexts.current.lang.startsWith("pt"))
    Modal(onDismiss = onClose) {
        Label(tr("update_available", info.version), 20, FontWeight.Bold, align = TextAlign.Center)
        if (lines.isNotEmpty()) {
            Label(tr("update_news"), 14, FontWeight.SemiBold, C.sub)
            Column(Modifier.heightIn(max = 220.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (l in lines) Label("• $l", 14, color = C.text)
            }
        }
        Label(tr("update_hint"), 13, color = C.sub, align = TextAlign.Center)
        Btn(tr("update_get"), modifier = Modifier.fillMaxWidth()) { onUpdate(); onClose() }
        Btn(tr("update_later"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { onClose() }
    }
}

/** The start screen: mascot to play with, the buttons that lead to every other screen and the update notice. */
@Composable
fun HomeScreen(p: Progress, update: app.almighty.game24.engine.Updates.Info?, onUpdate: (app.almighty.game24.engine.Updates.Info) -> Unit, onGo: (Screen) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val side = minOf(maxWidth - 48.dp, 360.dp)
        val tileW = (side - GAP) / 2
        // Settings: tap for the settings, press and hold for the parents menu. The mascot is for playing with.
        Tile(48.dp, Modifier.align(Alignment.TopEnd).padding(16.dp).size(48.dp), desc = tr("settings"), onLongClick = { onGo(Screen.Parents) }, onClick = { onGo(Screen.Settings) }) { GlyphIcon(Icon.Settings, C.text) }
        Tile(48.dp, Modifier.align(Alignment.TopEnd).padding(end = 196.dp, top = 16.dp).size(48.dp), desc = tr("wardrobe"), onClick = { onGo(Screen.Wardrobe) }) { GlyphIcon(Icon.Hanger, C.text) }
        Tile(48.dp, Modifier.align(Alignment.TopEnd).padding(end = 136.dp, top = 16.dp).size(48.dp), desc = tr("collection"), onClick = { onGo(Screen.Collection) }) { GlyphIcon(Icon.Egg, C.text) }
        var cue by remember { mutableStateOf<Cue?>(null) }
        // She chirps on her own on the home screen: soon after it opens, then every few seconds.
        LaunchedEffect(Unit) {
            delay(Random.nextLong(1200, 3000))
            // Nobody touching: a few chirps, then she waits quietly.
            repeat(5) {
                Sounds.idle()
                if (Random.nextInt(3) == 0) cue = Cue(listOf(Act.Smile, Act.Nod, Act.Crest, Act.Hop, Act.Wink).random())
                delay(Random.nextLong(15000, 35000))
            }
        }
        var muted by remember { mutableStateOf(p.muted) }
        Tile(48.dp, Modifier.align(Alignment.TopEnd).padding(end = 76.dp, top = 16.dp).size(48.dp), desc = tr(if (muted) "sound_on" else "sound_off"), onClick = {
            muted = !muted; p.setMuted(muted); Sounds.muted = muted
            if (!muted) Sounds.play(app.almighty.game24.engine.Chirps.Kind.Piu)
        }) { GlyphIcon(if (muted) Icon.Mute else Icon.Sound, C.text, active = false) }
        var showUpdate by remember { mutableStateOf(false) }
        if (update != null && showUpdate) UpdateDialog(update, onUpdate = { onUpdate(update) }, onClose = { showUpdate = false })
        if (update != null) {
            Row(Modifier.align(Alignment.TopCenter).padding(top = 76.dp).height(44.dp).clip(RoundedCornerShape(24.dp)).background(Pal.Blue)
                .clickable { showUpdate = true }.padding(horizontal = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                Label(tr("update_available", update.version) + " · " + tr("update_see"), 14, FontWeight.SemiBold, Color.White)
            }
        }
        val land = LocalLayout.current.landscape
        // The cockatiel with "24" and the seeds. In a wide window she goes to the free side.
        val mascotBlock: @Composable (Dp) -> Unit = { size ->
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
            // Playing with her: a tap, a double tap, a long press and a stroke each get a different reaction.
            Mascot(
                size, cue = cue,
                modifier = Modifier.pointerInput(Unit) {
                    detectTapGestures(
                        onTap = { cue = Cue(listOf(Act.Wink, Act.Smile, Act.Hop, Act.Nod, Act.Giggle, Act.Wow).random()); Sounds.tap() },
                        onDoubleTap = { cue = Cue(listOf(Act.Twirl, Act.Dance, Act.Bounce).random()); Sounds.delight() },
                        onLongPress = { cue = Cue(Act.Nuzzle); Sounds.pet() },
                    )
                }.pointerInput(Unit) {
                    var walked = 0f
                    var last = 0L
                    detectDragGestures(onDragStart = { walked = 0f }, onDrag = { change, amount ->
                        change.consume()
                        walked += amount.getDistance()
                        val now = System.currentTimeMillis()
                        if (walked > this.size.width * 0.8f && now - last > 900) {
                            walked = 0f; last = now
                            cue = Cue(listOf(Act.Nuzzle, Act.Hearts, Act.Giggle, Act.Smile).random()); Sounds.pet()
                        }
                    })
                },
            )
            Label("24", 56, FontWeight.Bold, Pal.Blue)
            Label(tr("seeds_fmt", p.totalSeeds()), 15, color = C.sub)
            }
        }
        if (land) SideContent { BoxWithConstraints(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { mascotBlock(minOf(maxWidth * 0.75f, maxHeight * 0.5f, 300.dp)) } }
        // The buttons are sized by the room that is left, so nothing is pushed over the icons at the top (small tablets, big text).
        // (the icons need the top 96 dp; the "24" and the seeds need about 90 dp)
        val inner = maxHeight - 96.dp
        val tileMax = if (land) (inner - GAP) / 2 else (inner - 90.dp - 80.dp - GAP * 2) / 2
        val tile = minOf(tileW, tileMax).coerceAtLeast(84.dp)
        val mascotSize = (inner - 90.dp - tile * 2 - GAP * 2).coerceIn(64.dp, 160.dp)
        Column(Modifier.fillMaxSize().padding(start = 24.dp, end = 24.dp, top = 72.dp, bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Spacer(Modifier.weight(1f))
            if (!land) mascotBlock(mascotSize)
            Spacer(Modifier.weight(1f))
            Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                // Play: go to the first open game that is not complete, or to a free game when all are done.
                Tile(tile, bg = Pal.Blue, borderColor = Pal.Blue, onClick = {
                    var go: Screen? = null
                    loop@ for (t in p.startTier..Tier.COUNT) for (l in 1..Worlds.of(t).games) {
                        if (p.levelOpen(t, l) && p.seedsFor(t, l) < Worlds.SEEDS_PER_GAME) { go = Screen.Play(t, l, t * 100000L + l); break@loop }
                    }
                    onGo(go ?: Screen.Play(maxOpenTier(p), 0, System.nanoTime()))
                }) { Label(tr("play"), 24, FontWeight.Bold, Color.White) }
                Tile(tile, onClick = { onGo(Screen.Tabuada) }) { Label(tr("practice"), 20, FontWeight.SemiBold) }
            }
            Spacer(Modifier.height(GAP))
            Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                Tile(tile, onClick = { onGo(Screen.Worlds) }) { Label(tr("worlds"), 20, FontWeight.SemiBold) }
                Tile(tile, onClick = { onGo(Screen.Play(Random.nextInt(p.startTier, maxOpenTier(p) + 1), 0, System.nanoTime())) }) { Label(tr("free_play"), 20, FontWeight.SemiBold) }
            }
        }
    }
}
