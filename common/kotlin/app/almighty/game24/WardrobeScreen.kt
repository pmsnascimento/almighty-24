// Wardrobe screen: dress a cockatiel with the accessories the player owns.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.draw.clip
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.almighty.game24.engine.*
import kotlinx.coroutines.delay
import kotlin.random.Random

/** How many different "swipe to change" messages exist. */
const val WARD_HINTS = 10

/** The wardrobe: pick a cockatiel, a place on the body, and what she wears there. Each cockatiel has her own clothes. */
@Composable
fun WardrobeScreen(p: Progress, onBack: () -> Unit) {
    val T = LocalTexts.current
    val owned = Skins.all.filter { p.owns(it.id) }
    var skinId by remember { mutableStateOf(p.selectedSkin) }
    var slotI by remember { mutableIntStateOf(0) }
    // The special page shows the accessories of the special times of the year that are open today.
    var special by remember { mutableStateOf(false) }
    val seasons = remember { Accessories.activeSeasons() }
    var rev by remember { mutableIntStateOf(0) }
    // A present that was never opened waits in the list, wrapped. Tapping it opens it.
    var gift by remember { mutableStateOf<Triple<Int, Int, Int>?>(null) }
    var text by remember { mutableStateOf(T.get(if (p.accCount() > 0) "ward_hi" else "ward_empty")) }
    var speakId by remember { mutableIntStateOf(1) }
    var shown by remember { mutableStateOf(true) }
    var cue by remember { mutableStateOf<Cue?>(null) }
    LaunchedEffect(speakId) { shown = true; delay(readTime(text)); shown = false }
    // Swipe sideways to change the cockatiel.
    fun other(d: Int) {
        if (owned.size < 2) return
        val i = owned.indexOfFirst { it.id == skinId }
        skinId = owned[(i + d + owned.size) % owned.size].id; cue = Cue(Act.Hop); Sounds.tap()
    }
    // From time to time she looks to the side and peeps, to tell the player to swipe.
    var lastHint by remember { mutableIntStateOf(-1) }
    LaunchedEffect(owned.size) {
        if (owned.size < 2) return@LaunchedEffect
        delay(Random.nextLong(7000, 13000))
        repeat(4) {
            var n = Random.nextInt(WARD_HINTS)
            if (n == lastHint) n = (n + 1) % WARD_HINTS
            lastHint = n
            text = T.get("ward_swipe_${n + 1}"); speakId++
            cue = Cue(if (Random.nextBoolean()) Act.Left else Act.Right)
            Sounds.hint()
            delay(readTime(text).toLong() * 1000 + Random.nextLong(12000, 26000))
        }
    }
    val skin = Skins.byId(skinId)
    val slot = Slot.entries[slotI]
    val dress = remember(rev, skinId) { p.outfit(skinId) }
    // Shows a message in the speech bubble.
    fun say(t: String) { text = t; speakId++ }
    NoSide()
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("wardrobe"), onBack)
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 16.dp).pointerInput(owned.size, skinId) {
                var dx = 0f
                detectHorizontalDragGestures(onDragStart = { dx = 0f }, onDragEnd = { if (dx < -60f) other(1) else if (dx > 60f) other(-1) }) { _, d -> dx += d }
            },
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Mascot(120.dp, Mood.Idle, skin = skin, cue = cue, dress = dress)
                Label(tr(skin.nameKey), 13, FontWeight.SemiBold, C.sub)
                // Dots show how many cockatiels there are and which one is on.
                if (owned.size > 1) Row(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (o in owned.take(12)) Box(Modifier.size(if (o.id == skinId) 7.dp else 5.dp).clip(androidx.compose.foundation.shape.CircleShape).background(if (o.id == skinId) Pal.Blue else C.border))
                }
            }
            Column(Modifier.weight(1f), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(Modifier.fillMaxWidth().height(70.dp), contentAlignment = Alignment.CenterStart) { Pop(shown) { Bubble(text) } }
                Box(
                    Modifier.clip(RoundedCornerShape(12.dp)).background(C.card).border(1.dp, C.border, RoundedCornerShape(12.dp))
                        .clickable { p.strip(skinId); rev++; say(AccSay.offAll(T, p.male)); cue = Cue(Act.Shake); Sounds.rustle() }
                        .semantics { contentDescription = T.get("ward_strip") }.padding(horizontal = 10.dp, vertical = 7.dp),
                ) { Label(tr("ward_strip"), 12, FontWeight.SemiBold) }
            }
        }
        Spacer(Modifier.height(8.dp))
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for (sl in Slot.entries) {
                val on = sl == slot && !special
                val w = dress[sl.ordinal]
                Tile(null, Modifier.weight(1f), bg = if (on) C.bubble else C.card, borderColor = if (on) Pal.Blue else C.border, borderWidth = if (on) 3.dp else 1.dp,
                    desc = tr(sl.key), onClick = { slotI = sl.ordinal; special = false }) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        if (w > 0) AccIcon(w, 34.dp) else Spacer(Modifier.size(34.dp))
                        Label(tr(sl.key), 12, FontWeight.SemiBold, if (on) C.text else C.sub)
                    }
                }
            }
            // The special button only exists while a special time of the year is open.
            if (seasons.isNotEmpty()) Tile(null, Modifier.weight(1f), bg = if (special) C.bubble else C.card, borderColor = if (special) Pal.Blue else C.border, borderWidth = if (special) 3.dp else 1.dp,
                desc = tr("ward_special"), onClick = { special = true; say(T.get("ward_special_say")); Sounds.rustle() }) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    androidx.compose.foundation.Canvas(Modifier.size(34.dp)) {
                        val k = size.width / 100f
                        val pts = List(10) { i -> val r = if (i % 2 == 0) 46f else 20f; val an = -Math.PI.toFloat() / 2 + i * Math.PI.toFloat() / 5; androidx.compose.ui.geometry.Offset(50f + r * kotlin.math.cos(an), 54f + r * kotlin.math.sin(an)) * k }
                        drawPath(androidx.compose.ui.graphics.Path().apply { moveTo(pts[0].x, pts[0].y); for (q in pts.drop(1)) lineTo(q.x, q.y); close() }, androidx.compose.ui.graphics.Color(0xFFF2C94C))
                    }
                    Label(tr("ward_special"), 12, FontWeight.SemiBold, if (special) C.text else C.sub)
                }
            }
        }
        val visible = remember(seasons) { Accessories.visibleIds() }
        Label(tr("ward_count", visible.count { p.ownsAcc(it) }, visible.size), 14, FontWeight.SemiBold, C.sub, modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp))
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            // The normal page lists one place of the body. The special page lists every open season, one after the other.
            val groups: List<Pair<String?, List<Int>>> = if (special) seasons.map { it to Accessories.idsOfSeason(it) } else listOf(null to Accessories.idsOf(slot))
            for ((season, ids) in groups) {
              if (season != null) Label(tr("season_$season"), 14, FontWeight.SemiBold, C.text, modifier = Modifier.padding(top = 6.dp))
              for (row in ids.chunked(4)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (id in row) {
                        val own = p.ownsAcc(id)
                        val wrapped = !own && p.hasPendingGift(id)
                        val place = Accessories.slotOf(id) ?: slot
                        val worn = dress[place.ordinal] == id
                        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Tile(null, Modifier.fillMaxWidth(), bg = if (worn) C.bubble else C.card, borderColor = if (worn) Pal.Blue else C.border, borderWidth = if (worn) 4.dp else 1.dp,
                                desc = if (own) tr("acc_$id") else if (wrapped) tr("gift_tap") else tr("locked"),
                                onClick = {
                                    if (own) {
                                        p.wear(skinId, id); rev++
                                        val on = p.outfit(skinId)[place.ordinal] == id
                                        say(if (on) AccSay.wear(T, id, p.male) else AccSay.off(T, id, p.male))
                                        cue = Cue((if (on) listOf(Act.Twirl, Act.Giggle, Act.Hop, Act.Wink, Act.Hearts, Act.Stars, Act.Bounce) else listOf(Act.Nod, Act.Smile, Act.Wink, Act.Crest)).random())
                                        Sounds.rustle()
                                    } else if (wrapped) { gift = Triple(id, Accessories.wrapFor(id), Random.nextInt(5, 13)); say(T.get("gift_tap")); Sounds.rustle() }
                                    else { say(T.get("acc_locked")); Sounds.rustle() }
                                }) {
                                if (own) AccIcon(id, 56.dp)
                                else androidx.compose.foundation.Canvas(Modifier.size(40.dp)) { drawGift(0f, 0f, size.width, if (wrapped) Accessories.wrapFor(id) else id, 0f, 0f, -1f, !wrapped) }
                            }
                            if (own) Label(tr("acc_$id"), 11, FontWeight.SemiBold, align = TextAlign.Center) else Spacer(Modifier.height(14.dp))
                        }
                    }
                    repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
                }
              }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
    gift?.let { (id, wrap, need) ->
        GiftDialog(id, wrap, need, onOpen = { p.giveAcc(id); rev++ }, onClose = { gift = null }, onWear = {
            p.putOn(skinId, id); rev++; gift = null
            say(AccSay.wear(T, id, p.male)); cue = Cue(listOf(Act.Twirl, Act.Giggle, Act.Hearts, Act.Bounce).random()); Sounds.rustle()
        })
    }
}
