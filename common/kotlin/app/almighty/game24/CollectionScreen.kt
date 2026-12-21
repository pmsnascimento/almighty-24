// Collection screen: the cockatiels the player has won.
package app.almighty.game24

import androidx.compose.animation.core.*
import androidx.compose.foundation.border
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

/** All cockatiels. Owned ones can be chosen as the mascot; the others show a mystery egg. */
@Composable
fun CollectionScreen(p: Progress, onBack: () -> Unit, onPick: (String) -> Unit, onWardrobe: () -> Unit = {}) {
    val T = LocalTexts.current
    var selected by remember { mutableStateOf(p.selectedSkin) }
    Column(Modifier.fillMaxSize()) {
        TopBar(tr("collection"), onBack)
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(GAP)) {
            Skins.all.chunked(3).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(GAP)) {
                    for (sk in row) {
                        val own = p.owns(sk.id)
                        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Tile(
                                null, Modifier.fillMaxWidth(), bg = if (selected == sk.id) C.bubble else C.card,
                                borderColor = if (selected == sk.id) Pal.Blue else C.border, borderWidth = if (selected == sk.id) 4.dp else 1.dp,
                                desc = if (own) tr(sk.nameKey) else tr("locked"),
                                onClick = if (own) ({
                                    if (selected != sk.id) { Toast.show(T.get("mascot_toast", T.get(sk.nameKey))); Sounds.delight() }
                                    selected = sk.id; p.select(sk.id); onPick(sk.id)
                                }) else null,
                            ) {
                                if (own) Mascot(76.dp, Mood.Idle, skin = sk, lively = false)
                                else EggMystery(Modifier.size(60.dp, 76.dp))
                            }
                            if (own) Label(tr(sk.nameKey), 13, FontWeight.SemiBold, align = TextAlign.Center)
                            else Label(tr("complete_world", Worlds.numberOfSkin(sk.id)), 11, color = C.sub, align = TextAlign.Center)
                        }
                    }
                    repeat(3 - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
            // The accessories have their own wardrobe.
            Btn(tr("wardrobe"), Kind.Secondary, modifier = Modifier.fillMaxWidth()) { onWardrobe() }
            Spacer(Modifier.height(8.dp))
        }
    }
}
