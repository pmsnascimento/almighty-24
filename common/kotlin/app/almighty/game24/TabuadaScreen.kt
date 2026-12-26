// Times-table practice and the question that unlocks the help of a game.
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
import app.almighty.game24.engine.Cat
import androidx.compose.ui.draw.clip
import androidx.compose.foundation.background
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import kotlinx.coroutines.delay
import kotlin.random.Random

/** The acts the mascot does at a win party. */
val PARTY_ACTS = listOf(Act.Bounce, Act.Dance, Act.Twirl, Act.Giggle, Act.Dance, Act.Wow, Act.Bounce, Act.Twirl)

/** The times table as a game of its own: question after question, no seeds and no end. */
@Composable
fun TabuadaScreen(p: Progress, onBack: () -> Unit) {
    val tab = remember { Tabuada(System.nanoTime()) }
    val lang = LocalTexts.current.lang
    val phrases = remember(lang, Look.male) { Phrases(lang, male = Look.male) }
    var q by remember { mutableStateOf(tab.helpQuestion()) }
    var picked by remember { mutableStateOf<Int?>(null) }
    var mood by remember { mutableStateOf(Mood.Idle) }
    var pulse by remember { mutableIntStateOf(0) }
    var text by remember { mutableStateOf("") }
    var shown by remember { mutableStateOf(false) }
    var speakId by remember { mutableIntStateOf(0) }
    var thought by remember { mutableStateOf<String?>(null) }
    var hint by remember { mutableStateOf(false) }
    var streak by remember { mutableIntStateOf(0) }
    var total by remember { mutableIntStateOf(0) }
    // Between 10 and 20 right answers in a row she earns something to wear.
    var accRun by remember { mutableIntStateOf(0) }
    var accGoal by remember { mutableIntStateOf(Random.nextInt(10, 21)) }
    var gift by remember { mutableStateOf<Triple<Int, Int, Int>?>(null) }
    val texts = LocalTexts.current
    var cue by remember { mutableStateOf<Cue?>(null) }
    var party by remember { mutableStateOf<Int?>(null) }
    val bad = tr("tabuada_bad", q.answer)
    // She knows this is the times table, so she speaks about the times table.
    LaunchedEffect(Unit) { text = phrases.say(Cat.TabStart); speakId++; Sounds.greet() }
    LaunchedEffect(party) { if (party != null) { delay(3600); party = null } }
    var speakUntil by remember { mutableLongStateOf(0L) }
    LaunchedEffect(speakId) { if (speakId > 0) { shown = true; speakUntil = System.currentTimeMillis() + readTime(text) + SPEECH_PAUSE_MS; delay(readTime(text)); shown = false } }
    // After an answer, wait a moment and then show the next question.
    LaunchedEffect(picked) {
        if (picked != null) { delay(1700); q = tab.helpQuestion(); picked = null; mood = Mood.Idle }
    }
    // Waiting for an answer for a while: she thinks out loud.
    LaunchedEffect(q, picked, speakId) {
        thought = null
        // While she waits she thinks out loud or chats about something, with a small chirp each time.
        if (picked == null) {
            delay(Random.nextLong(9000, 12000))
            // Never in the middle of a line she is still saying: wait until it was read.
            while (System.currentTimeMillis() < speakUntil) delay(500)
            // Only when the player is slow: she thinks (a tiny peep) or gives a times table hint.
            hint = p.indirectHelp && Random.nextBoolean()
            thought = phrases.say(if (hint) Cat.TabHint else Cat.TabThink)
            Sounds.think(); cue = Cue(Act.Think)
            speakUntil = System.currentTimeMillis() + readTime(thought ?: "") + SPEECH_PAUSE_MS
            delay(readTime(thought ?: "")); thought = null
        }
    }
    Box(Modifier.fillMaxSize()) {
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("practice_title"), onBack)
        BoxWithConstraints(Modifier.weight(1f).fillMaxWidth()) {
            val side = minOf(maxWidth - 32.dp, 420.dp)
            val t = (side - GAP * 2) / 3
            val land = LocalLayout.current.landscape
            if (land) SideContent {
                // The bubble sits above her with its tail pointing down, in a band of fixed height so she never moves.
                BoxWithConstraints(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { val sideH = this.maxHeight; Column(Modifier.padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                     Box(Modifier.widthIn(max = 380.dp).heightIn(min = 150.dp), contentAlignment = Alignment.BottomCenter) {
                         val content = if (shown) text to false else thought?.let { it to !hint }
                         val holder = remember { arrayOf("" to false) }
                         if (content != null) holder[0] = content
                         Pop(content != null) { Bubble(holder[0].first, thought = holder[0].second, down = true) }
                     }
                     Mascot(minOf(220.dp, (sideH - 230.dp).coerceAtLeast(100.dp)), mood, pulse, cue = cue)
                 } }
            }
            Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(GAP * 2, Alignment.CenterVertically)) {
                if (!land) Row(Modifier.width(side).height(96.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Mascot(80.dp, mood, pulse, cue = cue)
                    Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        val content = if (shown) text to false else thought?.let { it to !hint }
                        val holder = remember { arrayOf("" to false) }
                        if (content != null) holder[0] = content
                        Pop(content != null) { Bubble(holder[0].first, thought = holder[0].second) }
                    }
                }
                Box(
                    Modifier.width(side).height(side * 0.4f).clip(RoundedCornerShape(28.dp)).background(C.card).border(1.dp, C.border, RoundedCornerShape(28.dp)),
                    contentAlignment = Alignment.Center,
                ) { Label(q.text, (side.value * 0.15f).toInt(), FontWeight.Bold, Pal.Blue, TextAlign.Center) }
                Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                    for (o in q.options) {
                        val done = picked != null
                        val right = q.isCorrect(o)
                        val mine = picked == o
                        Tile(
                            t, enabled = true, desc = "$o",
                            bg = if (done && right) Pal.Green else C.card,
                            borderColor = if (done && mine && !right) Pal.Orange else C.border,
                            borderWidth = if (done && mine && !right) 4.dp else 1.dp,
                            onClick = if (!done) ({
                                picked = o
                                p.recordAnswer(right)
                                mood = if (right) Mood.Good else Mood.Curious
                                pulse++
                                if (right) {
                                    streak++; total++
                                    accRun++
                                    if (accRun >= accGoal) {
                                        accRun = 0; accGoal = Random.nextInt(10, 21)
                                        // While a special time of the year is open, some presents come wrapped for it.
                                        val pick = Accessories.pickGift({ p.ownsAcc(it) })
                                        if (pick != null) { p.addPendingGift(pick); gift = Triple(pick, Accessories.wrapFor(pick), Random.nextInt(5, 13)); Sounds.delight() }
                                    }
                                    // Every kind of reaction has its own words, sound and movement, and the choice is random.
                                    when {
                                        total % 10 == 0 -> {
                                            text = phrases.say(Cat.TabMilestone); Sounds.win(); party = Random.nextInt(CELEBRATIONS)
                                            cue = Cue(listOf(Act.Twirl, Act.Dance, Act.Bounce, Act.Giggle).random())
                                        }
                                        streak >= 3 && streak % 3 == 0 -> {
                                            text = phrases.say(Cat.TabStreak); Sounds.streak()
                                            cue = Cue(listOf(Act.Dance, Act.Bounce, Act.Twirl, Act.Wow, Act.Stars).random())
                                        }
                                        Random.nextInt(4) == 0 -> {
                                            text = phrases.say(Cat.TabChat); Sounds.tap()
                                            cue = Cue(listOf(Act.Wink, Act.Nod, Act.Smile, Act.Giggle, Act.Crest).random())
                                        }
                                        else -> {
                                            text = phrases.say(Cat.TabGood); Sounds.good()
                                            cue = Cue(listOf(Act.Hop, Act.Bounce, Act.Nod, Act.Hearts, Act.Stars, Act.Wink, Act.Giggle, Act.Dance, Act.Smile).random())
                                        }
                                    }
                                } else {
                                    streak = 0; accRun = 0
                                    text = phrases.say(Cat.TabBad) + " " + bad
                                    Sounds.soft()
                                    cue = Cue(listOf(Act.Left, Act.Right, Act.Nod, Act.Crest).random())
                                }
                                speakId++
                            }) else null,
                        ) { Label("$o", (t.value * 0.4f).toInt(), FontWeight.Bold, if (done && right) Color.White else C.text) }
                    }
                }
            }
        }
    }
    party?.let { Celebration(it, Modifier.fillMaxSize()) }
    }
    gift?.let { (id, wrap, need) ->
        GiftDialog(id, wrap, need, onOpen = { p.giveAcc(id) }, onClose = { gift = null }, onWear = {
            p.putOn(p.selectedSkin, id); gift = null
            text = AccSay.wear(texts, id, p.male); speakId++; cue = Cue(listOf(Act.Twirl, Act.Giggle, Act.Hearts, Act.Bounce).random()); Sounds.rustle()
        })
    }
}

/** Times-table question that unlocks the help of a game. A right answer gives the help. */
@Composable
fun TabuadaDialog(p: Progress, practice: Boolean, onClose: (Boolean) -> Unit) {
    val tab = remember { Tabuada(System.nanoTime()) }
    var q by remember { mutableStateOf(tab.helpQuestion()) }
    var result by remember { mutableStateOf<Boolean?>(null) }
    Modal(onDismiss = { onClose(result == true) }) {
        Label(tr("help_title"), 18, FontWeight.SemiBold, C.sub, TextAlign.Center)
        Label(q.text, 40, FontWeight.Bold, Pal.Blue, TextAlign.Center)
        val r = result
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            val t = (maxWidth - GAP * 2) / 3
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(GAP, Alignment.CenterHorizontally)) {
                for (o in q.options) Tile(
                    t, enabled = r == null, desc = "$o",
                    bg = if (r != null && q.isCorrect(o)) Pal.Green else C.card,
                    onClick = { val right = q.isCorrect(o); p.recordAnswer(right); result = right },
                ) { Label("$o", 28, FontWeight.Bold, if (r != null && q.isCorrect(o)) Color.White else C.text) }
            }
        }
        if (r != null) {
            Label(if (r) tr("help_ok") else tr("tabuada_bad", q.answer), 17, FontWeight.SemiBold, if (r) Pal.Green else Pal.Orange, TextAlign.Center)
            if (!r) Btn(tr("tabuada_again"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { q = tab.helpQuestion(); result = null }
            Btn(tr("close"), modifier = Modifier.fillMaxWidth()) { onClose(r) }
        }
    }
}
