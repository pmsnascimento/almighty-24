// The puzzle screen: board, moves, help, win and the egg that hatches.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import app.almighty.game24.engine.Cat
import androidx.compose.ui.draw.clip
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import androidx.compose.ui.draw.alpha
import kotlin.random.Random

/** The most helps a player can use in one game. Each one costs a seed. */
const val MAX_HELPS = 2

/** How long after a line she keeps quiet about moves, so a child can read it (in milliseconds). */

/** One puzzle screen. The puzzle is made on a background thread from the seed, then the board is shown. */
@Composable
fun PlayScreen(p: Progress, s: Screen.Play, onGo: (Screen) -> Unit, onExit: () -> Unit, onSkin: (String) -> Unit = {}) {
    val puzzle by produceState<Puzzle?>(null, s) { value = withContext(Dispatchers.Default) { Generator(s.seed).next(s.tier) } }
    val pz = puzzle
    Column(Modifier.fillMaxSize()) {
        TopBar(
            if (s.level > 0) Worlds.of(s.tier).let { w -> val e = w.eggOf(s.level); "${tr("level_fmt", Worlds.eggNumber(s.tier, e))} · ${tr("game_fmt", s.level - w.firstLevel(e) + 1)}" } else tr("free_play"),
            onExit,
        )
        if (pz == null) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Label(tr("loading"), 18, color = C.sub) }
        } else key(pz) { Board(p, s, pz, onGo, onExit, onSkin) }
    }
}

/** Text key of the operator name (used for the accessible description). */
fun opName(op: Op) = when (op) { Op.ADD -> "op_add"; Op.SUB -> "op_sub"; Op.MUL -> "op_mul"; Op.DIV -> "op_div" }
/** Text key of the operator as a noun, used in the help message. */
fun opNoun(op: Op) = when (op) { Op.ADD -> "opn_add"; Op.SUB -> "opn_sub"; Op.MUL -> "opn_mul"; Op.DIV -> "opn_div" }
/** The symbol drawn on an operator tile. The minus uses a real minus sign. */
fun opSymbol(op: Op) = if (op == Op.SUB) "−" else op.symbol.toString()

/** What the mascot is about to say. Each case picks a message list and a sound. */
private sealed interface Say {
    /** A new game starts. */
    data object Start : Say
    /** She is back in the game after an undo or a restart. */
    data object Again : Say
    /** A good move. */
    data class Good(val n: Int) : Say
    /** The cards can no longer make 24. */
    data class Curious(val n: Int) : Say
    /** All cards are used and the result is not 24. */
    data class End(val n: Int) : Say
    /** The game is won. */
    data object Win : Say
    /** The help shows the next operation. */
    data class Help(val op: Op) : Say
    /** The help says to undo, because the cards cannot make 24 any more. */
    data object UndoIt : Say
}

/** The game board: mascot, four cards, four operators and the action buttons. It keeps all the state of one game. */
@Composable
fun Board(p: Progress, s: Screen.Play, pz: Puzzle, onGo: (Screen) -> Unit, onExit: () -> Unit, onSkin: (String) -> Unit) {
    // The cards and the operators change place in every game, so the player has to look.
    val game = remember { Game(pz.cards.shuffled()) }
    val ops = remember { Op.entries.shuffled() }
    var tick by remember { mutableIntStateOf(0) }
    var selA by remember { mutableStateOf<Int?>(null) }
    var selOp by remember { mutableStateOf<Op?>(null) }
    var hint by remember { mutableStateOf<Hint?>(null) }
    // Each game allows at most MAX_HELPS helps. Every help costs one seed of the reward.
    var helps by remember { mutableIntStateOf(0) }
    var say by remember { mutableStateOf<Say>(Say.Start) }
    var speakId by remember { mutableIntStateOf(0) }
    var shown by remember { mutableStateOf(true) }
    var thought by remember { mutableStateOf<String?>(null) }
    var idea by remember { mutableStateOf(false) }
    var lastInput by remember { mutableIntStateOf(0) }
    var cue by remember { mutableStateOf<Cue?>(null) }
    LaunchedEffect(Unit) { if (Random.nextInt(100) < 70) Sounds.greet() }
    // Shows a message and plays the matching sound. Sounds are not played every time, so she does not feel noisy.
    var speakUntil by remember { mutableLongStateOf(0L) }
    fun speak(x: Say) {
        // A remark about a move waits until the child had time to read the last line.
        if ((x is Say.Good || x is Say.Curious) && System.currentTimeMillis() < speakUntil) { lastInput++; return }
        say = x; speakId++; lastInput++
        when (x) {
            is Say.Good -> { Sounds.good(); cue = Cue(listOf(Act.Hop, Act.Bounce, Act.Nod, Act.Smile, Act.Wink, Act.Hearts, Act.Stars, Act.Dance, Act.Giggle).random()) }
            is Say.Help -> { Sounds.help(); cue = Cue(listOf(Act.Wink, Act.Nod, Act.Crest).random()) }
            Say.Win -> Sounds.win()
            is Say.Curious, is Say.End, Say.UndoIt -> { Sounds.soft(); cue = Cue(listOf(Act.Left, Act.Right, Act.Crest, Act.Nod).random()) }
            Say.Start -> Sounds.greet()
            Say.Again -> Sounds.soft()
        }
    }
    var mood by remember { mutableStateOf(Mood.Idle) }
    var pulse by remember { mutableIntStateOf(0) }
    var won by remember { mutableStateOf(false) }
    val party = remember { Random.nextInt(CELEBRATIONS) }
    var asking by remember { mutableStateOf(false) }
    var showSolution by remember { mutableStateOf(false) }
    var reward by remember { mutableStateOf<Skin?>(null) }
    @Suppress("UNUSED_EXPRESSION") tick

    // Forgets the selected card and operator.
    fun clearSel() { selA = null; selOp = null }
    // Any touch resets the idle timer and hides a thought.
    fun touch() { lastInput++; thought = null }

    // Tap on a card: the first tap selects it, the second tap (after an operator) makes the move.
    fun onCard(i: Int) {
        touch()
        if (game.finished || game.cards[i] == null) return
        val a = selA; val op = selOp
        if (a != null && op != null && a != i) {
            if (game.apply(a, i, op)) {
                tick++; hint = null; pulse++
                if (game.finished) {
                    if (game.won) {
                        won = true; mood = Mood.Cheer; speak(Say.Win)
                        if (s.level > 0) { p.finishLevel(s.tier, s.level, Worlds.SEEDS_PER_GAME - helps); reward = p.pendingEgg(s.tier, s.level) }
                    } else { mood = Mood.Curious; speak(Say.End(game.moves)) }
                } else if (Solver.isSolvable(game.cards.filterNotNull())) {
                    // Good moves are not always answered: feedback should be varied, not constant.
                    mood = Mood.Good; Sounds.tick()
                    if (Random.nextInt(100) < 45) speak(Say.Good(game.moves)) else { lastInput++; if (Random.nextInt(100) < 35) cue = Cue(listOf(Act.Hop, Act.Smile, Act.Wink, Act.Nod).random()) }
                } else { mood = Mood.Curious; if (Random.nextInt(100) < 65) speak(Say.Curious(game.moves)) else lastInput++ }
            }
            clearSel()
        } else { selA = if (selA == i) null else i; selOp = null }
    }

    // Back to a calm start after undo or restart.
    fun reset() { tick++; hint = null; clearSel(); mood = Mood.Idle; speak(Say.Again) }

    val lang = LocalTexts.current.lang
    val phrases = remember(lang, Look.male) { Phrases(lang, male = Look.male) }
    val opNames = Op.entries.associateWith { tr(opNoun(it)) }
    val opText = (say as? Say.Help)?.let { tr(opNoun(it.op)) }.orEmpty()
    val text = remember(speakId) {
        when (val sy = say) {
            Say.Start -> phrases.say(Cat.Start)
            Say.Again -> phrases.say(Cat.Again)
            is Say.Good -> phrases.say(Cat.Good)
            is Say.Curious -> phrases.say(Cat.Curious)
            is Say.End -> phrases.say(Cat.End)
            Say.Win -> phrases.say(Cat.Win)
            is Say.Help -> phrases.say(Cat.Help, opText)
            Say.UndoIt -> phrases.say(Cat.Undo)
        }
    }
    // The bubble is only there while she speaks. When the player waits for a while she thinks out loud.
    // A line is shown for the whole reading time; nothing of her own (thought, remark about a move) starts before it ends.
    LaunchedEffect(speakId) { shown = true; speakUntil = System.currentTimeMillis() + readTime(text) + SPEECH_PAUSE_MS; delay(readTime(text)); shown = false }
    LaunchedEffect(lastInput) {
        // Nobody touching: she thinks out loud a few times, then waits quietly until the next touch.
        repeat(4) {
            delay(Random.nextLong(14_000, 22_000))
            if (won) return@LaunchedEffect
            while (System.currentTimeMillis() < speakUntil) delay(1_000)
            // Waiting a long time: she thinks (a tiny peep) or, when gentle hints are on, says a very light hint about this very game.
            val roll = Random.nextInt(10)
            val cat = if (!p.indirectHelp) Cat.Think else if (roll < 6) Cat.Nudge else if (roll < 8) Cat.Idea else Cat.Think
            idea = cat != Cat.Think
            thought = if (cat == Cat.Nudge) {
                when (val h = Hints.next(game, 3)) {
                    is Hint.Step -> {
                        val n = game.cards[if (Random.nextBoolean()) h.a else h.b]?.value?.toString().orEmpty()
                        val left = game.cards.count { it != null }
                        val word = if (lang == "pt") (when (left) { 4 -> "quatro"; 3 -> "três"; else -> "duas" }) else if (lang == "es") (when (left) { 4 -> "cuatro"; 3 -> "tres"; else -> "dos" }) else if (lang == "fr") (when (left) { 4 -> "quatre"; 3 -> "trois"; else -> "deux" }) else (when (left) { 4 -> "four"; 3 -> "three"; else -> "two" })
                        phrases.say(Cat.Nudge, opNames.getValue(h.op)).replace("{n}", n).replace("{left}", word)
                    }
                    else -> phrases.say(Cat.Undo)
                }
            } else phrases.say(cat)
            Sounds.think(); cue = Cue(Act.Think)
            speakUntil = System.currentTimeMillis() + readTime(thought ?: "") + SPEECH_PAUSE_MS
            delay(readTime(thought ?: ""))
            thought = null
        }
    }
    val hot: Set<Int> = (hint as? Hint.Step)?.let { setOf(it.a, it.b) } ?: emptySet()
    val hotOp = (hint as? Hint.Step)?.op

    BoxWithConstraints(Modifier.fillMaxSize()) {
        // In a wide window the cockatiel and her bubble go to the free side, so the board gets the whole height.
        val land = LocalLayout.current.landscape
        val head = if (land) 0.dp else 96.dp
        val avail = maxHeight - head - GAP * (if (land) 3 else 4) - 16.dp - (if (p.showSolutions) 52.dp else 0.dp)
        if (land) SideContent {
            // The bubble sits above her with its tail pointing down, in a band of fixed height so she never moves.
            BoxWithConstraints(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { val sideH = this.maxHeight; Column(Modifier.padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                 Box(Modifier.widthIn(max = 380.dp).heightIn(min = 150.dp), contentAlignment = Alignment.BottomCenter) {
                     val content = if (shown) text to false else thought?.let { it to !idea }
                     val holder = remember { arrayOf("" to false) }
                     if (content != null) holder[0] = content
                     Pop(content != null) { Bubble(holder[0].first, thought = holder[0].second, down = true) }
                 }
                 Mascot(minOf(220.dp, (sideH - 230.dp).coerceAtLeast(100.dp)), mood, pulse, cue = cue)
             } }
        }
        val side = minOf(maxWidth - 32.dp, (avail + GAP * 1.5f) / 1.5f)
        val card = (side - GAP) / 2
        val small = (side - GAP * 3) / 4
        Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(GAP, Alignment.CenterVertically)) {
            if (!land) Row(Modifier.width(side).height(96.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Mascot(80.dp, mood, pulse, cue = cue)
                Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    val content = if (shown) text to false else thought?.let { it to !idea }
                    val holder = remember { arrayOf("" to false) }
                    if (content != null) holder[0] = content
                    Pop(content != null) { Bubble(holder[0].first, thought = holder[0].second) }
                }
            }
            for (r in 0..1) Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                for (c in 0..1) {
                    val i = r * 2 + c
                    val cardExpr = game.cards[i]
                    val label = cardExpr?.value?.toString() ?: ""
                    val glow = i in hot
                    val sel = selA == i
                    Tile(
                        card, bg = if (cardExpr == null) C.slot else if (sel) Pal.Blue else C.card,
                        borderColor = if (glow) Pal.Orange else if (sel) Pal.Blue else C.border,
                        borderWidth = if (sel || glow) 4.dp else 1.dp,
                        enabled = true, desc = label, onClick = if (cardExpr != null) ({ onCard(i) }) else null,
                    ) {
                        if (cardExpr != null) {
                            val fs = (card.value * (if (label.length <= 2) 0.46f else if (label.length <= 4) 0.34f else 0.22f)).toInt()
                            Label(label, fs, FontWeight.Bold, if (sel) Color.White else C.text, TextAlign.Center)
                        }
                    }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                for (op in ops) {
                    val on = selOp == op
                    Tile(
                        small, bg = if (on) Pal.Blue else C.card,
                        borderColor = if (hotOp == op) Pal.Orange else C.border, borderWidth = if (hotOp == op) 4.dp else 1.dp,
                        desc = opSymbol(op), onClick = { touch(); if (selA != null) selOp = if (on) null else op },
                    ) { Label(opSymbol(op), (small.value * 0.5f).toInt(), FontWeight.Bold, if (on) Color.White else C.text) }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                ActionTile(small, Icon.Undo, tr("undo"), game.canUndo && !won) { game.undo(); reset() }
                ActionTile(small * 2 + GAP, Icon.Help, tr("help") + " (" + (MAX_HELPS - helps) + ")", helps < MAX_HELPS && !won && !game.finished, big = true, height = small) { asking = true }
                ActionTile(small, Icon.Restart, tr("restart"), !won) { game.restart(); reset() }
            }
            if (p.showSolutions) Btn(tr("solution"), Kind.Secondary, enabled = !won, modifier = Modifier.width(side).height(40.dp)) { showSolution = true }
        }
    }

    if (asking) TabuadaDialog(p, practice = false, onClose = { right ->
        asking = false
        if (right) {
            helps++
            val h = Hints.next(game, 3)
            hint = h
            if (h is Hint.Step) { speak(Say.Help(h.op)); mood = Mood.Idle } else { speak(Say.UndoIt); mood = Mood.Curious }
            pulse++
        }
    })

    if (showSolution) Modal(onDismiss = { showSolution = false }) {
        val atoms = game.cards.filterNotNull()
        val sol = Solver.solutions(atoms).minByOrNull { Difficulty.cost(it) }?.toString() ?: pz.easiest.toString()
        Label(tr("solution_title"), 18, FontWeight.SemiBold, C.sub)
        Label("$sol = 24", 26, FontWeight.Bold, Pal.Blue, TextAlign.Center)
        Btn(tr("close"), modifier = Modifier.fillMaxWidth()) { showSolution = false }
    }

    // With a new cockatiel the player taps the egg until it opens; the rest of the screen waits for that.
    var opened by remember { mutableStateOf(false) }
    var phase by remember { mutableIntStateOf(0) }
    // A full egg appears only after she has celebrated for a while. If the player leaves before it opens, it stays closed in the levels list.
    var eggNow by remember { mutableStateOf(false) }
    if (won && reward != null) LaunchedEffect(Unit) { delay(EGG_DELAY_MS); eggNow = true }
    val early = won && reward != null && !eggNow && !opened
    val ready = won && (reward == null || opened)
    if (ready || early) LaunchedEffect(Unit) { delay(3300); Sounds.good(); delay(3000); Sounds.streak() }
    var chosen by remember { mutableStateOf(false) }
    if (opened) LaunchedEffect(Unit) { delay(800); Sounds.delight(); phase = 1; delay(400); phase = 2 }
    if (won && reward != null && eggNow && !opened) FullScreen {
        Hatch(reward!!, onOpen = { p.claimEgg(s.tier, s.level); opened = true }, party = party)
    }
    if (ready || early) FullScreen {
        val rw = if (opened) reward else null
        if (rw == null) {
            Box(contentAlignment = Alignment.Center) {
                Celebration(party, Modifier.fillMaxWidth().height(260.dp))
                val winCue = remember { Cue(PARTY_ACTS[party % PARTY_ACTS.size]) }
                Mascot(190.dp, Mood.Cheer, cue = winCue)
            }
        } else HatchedPose(rw, party, hearts = chosen)
        Label(if (rw == null) text else tr("hatch_title"), 24, FontWeight.Bold, align = TextAlign.Center)
        if (rw != null) {
            if (phase >= 1) Label(tr(rw.nameKey), 20, FontWeight.SemiBold, Pal.Blue) else Spacer(Modifier.height(26.dp))
            if (phase >= 2) {
                if (chosen) Btn(tr("mascot_chosen"), modifier = Modifier.fillMaxWidth()) {}
                else Btn(tr("choose_mascot"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { p.select(rw.id); onSkin(rw.id); chosen = true; Sounds.delight() }
            } else Spacer(Modifier.height(56.dp))
        }
        // What the game holds now: a replay with help never takes seeds away.
        SeedRow(if (s.level > 0) p.seedsFor(s.tier, s.level) else Worlds.SEEDS_PER_GAME - helps, Worlds.SEEDS_PER_GAME, 34.dp)
        Label(game.expression().orEmpty() + " = 24", 18, color = C.sub)
        if (s.level in 1 until Worlds.of(s.tier).games) {
            Btn(tr("next"), modifier = Modifier.fillMaxWidth()) { onGo(Screen.Play(s.tier, s.level + 1, s.tier * 100000L + s.level + 1)) }
        } else if (s.level == 0) {
            Btn(tr("next"), modifier = Modifier.fillMaxWidth()) { onGo(Screen.Play(s.tier, 0, System.nanoTime())) }
        }
        // Always possible, with or without all the seeds: play the same game again.
        Btn(tr("repeat"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) {
            onGo(Screen.Play(s.tier, s.level, if (s.level > 0) s.tier * 100000L + s.level else System.nanoTime()))
        }
        Btn(tr("home"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { onExit() }
    }
}

/** Time the cockatiel celebrates before a new egg shows up. */
const val EGG_DELAY_MS = 5_500L

/** A square button with an icon and a label. The [big] one is the filled help button. */
@Composable
fun ActionTile(width: Dp, icon: Icon, label: String, enabled: Boolean, big: Boolean = false, height: Dp = width, onClick: () -> Unit) {
    val shape = RoundedCornerShape(height * 0.22f)
    Box(
        Modifier.size(width, height).clip(shape).background(if (big) Pal.Blue.copy(alpha = if (enabled) 1f else 0.35f) else C.card)
            .border(1.dp, if (big) Pal.Blue else C.border, shape).alpha(if (enabled || !big) (if (enabled) 1f else 0.4f) else 1f)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick).semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
            GlyphIcon(icon, if (big) Color.White else C.text, active = enabled)
            Label(label, if (big) 14 else 11, FontWeight.SemiBold, if (big) Color.White else C.sub, TextAlign.Center)
        }
    }
}
