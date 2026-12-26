// The list of eggs and the games inside one egg.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.ui.semantics.Role
import kotlinx.coroutines.delay
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import androidx.compose.ui.draw.alpha

/** All eggs of all worlds in rows of three. */
@Composable
fun WorldsScreen(p: Progress, onGo: (Screen) -> Unit, onBack: () -> Unit) {
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("worlds"), onBack, tr("seeds_fmt", p.totalSeeds()))
        val eggs = Worlds.all.flatMap { w -> w.eggs.indices.map { w to it } }
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(GAP)) {
            // Three eggs in a row.
            for (row in eggs.withIndex().chunked(3)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(GAP)) {
                    for ((n, pair) in row) EggTile(p, pair.first, pair.second, n + 1, Modifier.weight(1f)) { onGo(Screen.Egg(pair.first.tier, pair.second)) }
                    repeat(3 - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
            Label(tr("unlock_world"), 13, color = C.sub, align = TextAlign.Center, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(8.dp))
        }
    }
}

/** One egg (a level). Its colour is the cockatiel inside. When it has hatched, the cockatiel shows instead. */
@Composable
fun EggTile(p: Progress, w: WorldDef, i: Int, number: Int, modifier: Modifier, onClick: () -> Unit) {
    val egg = w.eggs[i]
    val open = p.eggOpen(w.tier, i)
    val hatched = p.eggHatched(w.tier, i)
    Tile(null, modifier, bg = C.bg, borderColor = if (open) (if (hatched) egg.skin.crest else Pal.Blue) else C.border, borderWidth = if (open) 3.dp else 1.dp,
        desc = tr("level_fmt", number), onClick = if (open) onClick else null) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
            if (hatched) Mascot(52.dp, Mood.Idle, skin = egg.skin, lively = false)
            else EggMystery(Modifier.size(42.dp, 52.dp).alpha(if (open) 1f else 0.5f))
            Label("$number", 18, FontWeight.Bold, if (open) C.text else C.sub)
            Label("${p.eggSeeds(w.tier, i)}/${p.eggMaxSeeds(w.tier, i)}", 11, FontWeight.SemiBold, C.sub)
        }
    }
}

/** The games inside one egg, with the seeds of each. */
@Composable
fun EggScreen(p: Progress, s: Screen.Egg, onGo: (Screen) -> Unit, onBack: () -> Unit, onSkin: (String) -> Unit = {}) {
    val w = Worlds.of(s.tier)
    val egg = w.eggs[s.egg]
    val first = w.firstLevel(s.egg)
    val missing = p.eggMaxSeeds(s.tier, s.egg) - p.eggSeeds(s.tier, s.egg)
    // A full egg that was never opened waits here, closed. Tapping it starts the hatching.
    var rev by remember { mutableIntStateOf(0) }
    var hatching by remember { mutableStateOf(false) }
    var opened by remember { mutableStateOf(false) }
    var chosen by remember { mutableStateOf(false) }
    var phase by remember { mutableIntStateOf(0) }
    val pending = rev >= 0 && p.eggPending(s.tier, s.egg)
    if (opened) LaunchedEffect(Unit) { delay(800); Sounds.delight(); phase = 1; delay(400); phase = 2 }
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("level_fmt", Worlds.eggNumber(s.tier, s.egg)), onBack)
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Panel(Modifier.fillMaxWidth()) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    if (p.eggHatched(s.tier, s.egg)) Mascot(72.dp, Mood.Idle, skin = egg.skin, lively = false)
                    else EggMystery(Modifier.size(56.dp, 72.dp).let { m -> if (pending) m.clickable(role = Role.Button, onClickLabel = tr("egg_tap")) { hatching = true } else m })
                    Column(Modifier.weight(1f)) {
                        Label(if (p.eggHatched(s.tier, s.egg)) tr(egg.skin.nameKey) else tr("egg_secret"), 20, FontWeight.SemiBold)
                        Label("${p.eggSeeds(s.tier, s.egg)}/${p.eggMaxSeeds(s.tier, s.egg)}", 15, color = C.sub)
                        Label(if (pending) tr("egg_tap") else if (missing > 0 && !p.eggHatched(s.tier, s.egg)) tr("seeds_goal", missing) else tr("egg_hatched"), 13, color = if (pending) Pal.Blue else C.sub)
                    }
                }
            }
            for (row in (first until first + egg.games).chunked(3)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(GAP)) {
                    for (l in row) {
                        val open = p.levelOpen(s.tier, l)
                        val n = p.seedsFor(s.tier, l)
                        Tile(null, Modifier.weight(1f), bg = C.card, borderColor = if (open) (if (p.eggHatched(s.tier, s.egg)) egg.skin.crest else Pal.Blue) else C.border, borderWidth = if (open) 3.dp else 1.dp,
                            desc = tr("game_fmt", l - first + 1), onClick = if (open) ({ onGo(Screen.Play(s.tier, l, s.tier * 100000L + l)) }) else null) {
                            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                Label("${l - first + 1}", 24, FontWeight.Bold, if (open) C.text else C.sub)
                                SeedRow(n, Worlds.SEEDS_PER_GAME, 22.dp)
                            }
                        }
                    }
                    repeat(3 - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
    if (hatching) FullScreen {
        if (!opened) Hatch(egg.skin, onOpen = { p.hatchEgg(s.tier, s.egg); opened = true; rev++ }, party = s.egg)
        else {
            HatchedPose(egg.skin, s.egg, hearts = chosen)
            Label(tr("hatch_title"), 24, FontWeight.Bold, align = TextAlign.Center)
            if (phase >= 1) Label(tr(egg.skin.nameKey), 20, FontWeight.SemiBold, Pal.Blue) else Spacer(Modifier.height(26.dp))
            if (phase >= 2) {
                if (chosen) Btn(tr("mascot_chosen"), modifier = Modifier.fillMaxWidth()) {}
                else Btn(tr("choose_mascot"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { p.select(egg.skin.id); onSkin(egg.skin.id); chosen = true; Sounds.delight() }
                Btn(tr("close"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { hatching = false }
            } else Spacer(Modifier.height(56.dp))
        }
    }
}
