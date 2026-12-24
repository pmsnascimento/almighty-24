// Parents menu and settings screens.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.random.Random

/**
 * The parents menu. A multiplication question keeps small children out. It holds the solution button, the start
 * world, the statistics and the reset.
 */
@Composable
fun ParentsScreen(p: Progress, onBack: () -> Unit, onReset: () -> Unit) {
    val gate = remember { Triple(Random.nextInt(6, 10), Random.nextInt(11, 13), 0) }
    val answer = gate.first * gate.second
    val options = remember { listOf(answer, answer + gate.second, answer - gate.first).shuffled() }
    var open by remember { mutableStateOf(false) }
    var startTier by remember { mutableIntStateOf(p.startTier) }
    var solutions by remember { mutableStateOf(p.showSolutions) }
    var confirm by remember { mutableStateOf(false) }
    var unlock by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("parents"), onBack)
        if (!open) {
            Column(Modifier.padding(24.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                Label(tr("parent_gate", gate.first, gate.second), 20, FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                    for (o in options) Tile(null, Modifier.weight(1f), onClick = { if (o == answer) open = true else onBack() }) { Label("$o", 24, FontWeight.Bold) }
                }
            }
        } else Column(Modifier.padding(horizontal = 16.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Panel(Modifier.fillMaxWidth()) {
                Label(tr("show_solutions"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Row(Modifier.fillMaxWidth(0.5f)) {
                    Choice(listOf(tr("off"), tr("on")), if (solutions) 1 else 0) { solutions = it == 1; p.setShowSolutions(solutions) }
                }
                Spacer(Modifier.height(16.dp))
                Label(tr("start_tier"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Choice((1..Tier.COUNT).map { "$it" }, startTier - 1, columns = 5) { startTier = it + 1; p.setStartTier(it + 1) }
                Spacer(Modifier.height(16.dp))
                Label(tr("stats_fmt", p.correct, p.answered), 15, color = C.sub)
            }
            Btn(tr("unlock_all"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { unlock = true }
            Btn(tr("reset_progress"), Kind.Danger, modifier = Modifier.fillMaxWidth()) { confirm = true }
            Spacer(Modifier.height(8.dp))
        }
    }
    if (unlock) Modal(onDismiss = { unlock = false }) {
        Label(tr("unlock_confirm"), 18, FontWeight.SemiBold, align = TextAlign.Center)
        Btn(tr("unlock_all"), modifier = Modifier.fillMaxWidth()) { p.unlockAll(); unlock = false; onReset(); onBack() }
        Btn(tr("cancel"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { unlock = false }
    }
    if (confirm) Modal(onDismiss = { confirm = false }) {
        Label(tr("reset_confirm"), 20, FontWeight.SemiBold, align = TextAlign.Center)
        Btn(tr("delete"), Kind.Danger, modifier = Modifier.fillMaxWidth()) { p.reset(); confirm = false; onReset(); onBack() }
        Btn(tr("cancel"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { confirm = false }
    }
}

/** Rows of equal square choices. All labels use one font size. */
@Composable
fun Choice(labels: List<String>, selected: Int, columns: Int = labels.size, onPick: (Int) -> Unit) {
    val fontSize = if (labels.any { it.length > 4 }) 13 else 20
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        labels.withIndex().chunked(columns).forEach { row ->
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for ((i, l) in row) {
                    Tile(null, Modifier.weight(1f), bg = if (i == selected) Pal.Blue else C.bg, onClick = { onPick(i) }) {
                        Label(l, fontSize, FontWeight.SemiBold, if (i == selected) Color.White else C.text, TextAlign.Center)
                    }
                }
                repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

/** Theme, language, mascot gender, update check and the about section. */
/** The small blue title of a group of settings. */
@Composable
private fun SectionTitle(text: String) {
    Label(text, 14, FontWeight.Bold, Pal.Blue)
    Spacer(Modifier.height(12.dp))
}

@Composable
fun SettingsScreen(p: Progress, version: String, openUrl: (String) -> Unit, onBack: () -> Unit, onTheme: (Int) -> Unit, onLanguage: (Int) -> Unit, onHand: (Boolean) -> Unit = {}, onSize: (Int) -> Unit = {}) {
    var theme by remember { mutableIntStateOf(p.theme) }
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("settings"), onBack)
        Column(Modifier.padding(horizontal = 16.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            // The settings are grouped in titled cards: look, language, game and sound.
            Panel(Modifier.fillMaxWidth()) {
                SectionTitle(tr("sec_look"))
                Label(tr("setting_theme"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Choice(listOf("theme_auto", "theme_light", "theme_dark", "theme_amoled").map { tr(it) }, theme) { theme = it; p.setTheme(it); onTheme(it) }
                Spacer(Modifier.height(16.dp))
                Label(tr("setting_size"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                var size by remember { mutableIntStateOf(p.uiSize) }
                Choice(listOf(tr("size_s"), tr("size_m"), tr("size_l"), tr("size_xl")), size, columns = 4) { size = it; onSize(it) }
            }
            Panel(Modifier.fillMaxWidth()) {
                SectionTitle(tr("sec_language"))
                Choice(listOf(tr("theme_auto"), "Português", "English"), p.language, columns = 4) { if (it != p.language) onLanguage(it) }
            }
            Panel(Modifier.fillMaxWidth()) {
                SectionTitle(tr("sec_game"))
                Label(tr("setting_gender"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                var male by remember { mutableStateOf(p.male) }
                Choice(listOf(tr("gender_f"), tr("gender_m")), if (male) 1 else 0, columns = 4) { male = it == 1; p.setMale(male) }
                Spacer(Modifier.height(16.dp))
                Label(tr("setting_hand"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                var left by remember { mutableStateOf(p.leftHanded) }
                Choice(listOf(tr("hand_right"), tr("hand_left")), if (left) 1 else 0, columns = 4) { left = it == 1; onHand(left) }
                Spacer(Modifier.height(16.dp))
                Label(tr("setting_nudges"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                var nudges by remember { mutableStateOf(p.indirectHelp) }
                Choice(listOf(tr("off"), tr("on")), if (nudges) 1 else 0, columns = 4) { nudges = it == 1; p.setIndirectHelp(nudges) }
            }
            Panel(Modifier.fillMaxWidth()) {
                SectionTitle(tr("sec_sound"))
                Label(tr("setting_haptics"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                var buzz by remember { mutableIntStateOf(p.haptics) }
                Choice(listOf(tr("off"), tr("buzz_low"), tr("buzz_mid"), tr("buzz_high")), buzz, columns = 4) { buzz = it; p.setHaptics(it); Sounds.haptics = it; Sounds.finish() }
            }
            if (LocalUpdates.current) Panel(Modifier.fillMaxWidth()) {
                var auto by remember { mutableStateOf(p.autoUpdate) }
                var status by remember { mutableStateOf("") }
                var found by remember { mutableStateOf<app.almighty.game24.engine.Updates.Info?>(null) }
                val scope = rememberCoroutineScope()
                val none = tr("update_none"); val fail = tr("update_fail"); val busy = tr("update_checking"); val availFmt = tr("update_available", "§")
                Label(tr("settings_updates"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Label(tr("update_auto"), 15, color = C.sub)
                Spacer(Modifier.height(8.dp))
                Row(Modifier.fillMaxWidth(0.5f)) { Choice(listOf(tr("off"), tr("on")), if (auto) 1 else 0) { auto = it == 1; p.setAutoUpdate(auto) } }
                Spacer(Modifier.height(12.dp))
                // A found version is only offered: the player reads what is new and decides.
                found?.let { UpdateDialog(it, onUpdate = { openUrl(it.url) }, onClose = { found = null }) }
                // Manual update check: runs on a background thread and shows the result below the button.
                Btn(tr("update_check"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) {
                    status = busy
                    scope.launch {
                        val r = withContext(Dispatchers.IO) { runCatching { Updater.check(version) } }
                        r.onSuccess { i -> if (i == null) status = none else { status = availFmt.replace("§", i.version); found = i } }.onFailure { status = fail }
                    }
                }
                if (status.isNotEmpty()) { Spacer(Modifier.height(8.dp)); Label(status, 15, FontWeight.SemiBold, C.sub) }
            }
            Panel(Modifier.fillMaxWidth()) {
                Label(tr("about"), 18, FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Label(tr("version_fmt", LocalVersion.current), 15, color = C.sub)
                Label(tr("about_licence"), 15, color = C.sub)
                Label(tr(if (LocalUpdates.current) "privacy_note" else "privacy_note_play"), 15, color = C.sub)
                Spacer(Modifier.height(12.dp))
                // Store builds (children's app) show no outside links.
                if (LocalUpdates.current) {
                    Btn(tr("about_source"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { openUrl(app.almighty.game24.engine.Updates.SOURCE) }
                    Spacer(Modifier.height(8.dp))
                    Btn(tr("about_versions"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { openUrl(app.almighty.game24.engine.Updates.PAGE) }
                }
            }
        }
    }
}
