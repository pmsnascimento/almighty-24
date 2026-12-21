// Cockatiel skins: the colours of every cockatiel in the game.
package app.almighty.game24

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.Color

/** Colours of one cockatiel. [mask] is the face patch, null for none. */
class Skin(
    val id: String, val nameKey: String, val world: Int,
    val head: Color, val crest: Color, val mask: Color?, val cheek: Color,
    val outline: Color = Color(0xFF7A5A3A), val eye: Color = Color(0xFF3A1F1E), val metal: Boolean = false,
)

/** The list of all cockatiel skins and the colours of each. */
object Skins {
    const val DEFAULT = "lutina"

    /** World 0 is the one every player starts with. Worlds 7 to 10 give the four metals. */
    val all: List<Skin> = listOf(
        Skin("lutina", "skin_lutina", 0, Color(0xFFF7DC4F), Color(0xFFF7DC4F), null, Color(0xFFF2672E)),
        Skin("cinzenta", "skin_cinzenta", 1, Color(0xFF9AA0A8), Color(0xFF9AA0A8), Color(0xFFF7DC4F), Color(0xFFF2672E)),
        Skin("perola", "skin_perola", 1, Color(0xFFD9D4C4), Color(0xFFEADF7A), Color(0xFFF7E27A), Color(0xFFF2672E)),
        Skin("canela", "skin_canela", 1, Color(0xFFC9A27E), Color(0xFFC9A27E), Color(0xFFF3D77A), Color(0xFFF2672E)),
        Skin("albina", "skin_albina", 2, Color(0xFFFFFFFF), Color(0xFFFFFFFF), null, Color(0xFFF7A8A0), eye = Color(0xFFC0182B)),
        Skin("facebranca", "skin_facebranca", 2, Color(0xFF9AA0A8), Color(0xFF9AA0A8), Color(0xFFFFFFFF), Color(0xFFC9CDD3)),
        Skin("arlequim", "skin_arlequim", 2, Color(0xFFF7DC4F), Color(0xFF9AA0A8), null, Color(0xFFF2672E)),
        Skin("pessego", "skin_pessego", 3, Color(0xFFFFC9A0), Color(0xFFFFB27A), Color(0xFFFFE3C8), Color(0xFFF2672E)),
        Skin("rosada", "skin_rosada", 4, Color(0xFFF5B8C8), Color(0xFFF08FAA), Color(0xFFFFE0E8), Color(0xFFE5484D)),
        Skin("safira", "skin_safira", 5, Color(0xFF7FB0F0), Color(0xFF4F86DC), Color(0xFFD7E7FB), Color(0xFFF2672E), Color(0xFF2A4A86)),
        Skin("esmeralda", "skin_esmeralda", 6, Color(0xFF7FD6A8), Color(0xFF3FB67D), Color(0xFFD4F4E3), Color(0xFFF2672E), Color(0xFF1F6B4A)),
        Skin("limao", "skin_limao", 3, Color(0xFFF4F08A), Color(0xFFEDE45A), Color(0xFFFFFBC8), Color(0xFFF2672E)),
        Skin("menta", "skin_menta", 3, Color(0xFFA8E6CF), Color(0xFF7FD1B0), Color(0xFFE3FAF0), Color(0xFFF2672E)),
        Skin("lilas", "skin_lilas", 4, Color(0xFFC9B6F2), Color(0xFFA58BE0), Color(0xFFEEE6FF), Color(0xFFE5484D)),
        Skin("coral", "skin_coral", 4, Color(0xFFFF9E8A), Color(0xFFFF7A63), Color(0xFFFFD9D0), Color(0xFFE5484D)),
        Skin("turquesa", "skin_turquesa", 5, Color(0xFF7ADBE0), Color(0xFF4FC3CA), Color(0xFFD9F7F9), Color(0xFFF2672E), Color(0xFF1F5B60)),
        Skin("indigo", "skin_indigo", 5, Color(0xFF8A93E8), Color(0xFF6670D6), Color(0xFFDDE0FB), Color(0xFFF2672E), Color(0xFF232A6B)),
        Skin("jade", "skin_jade", 6, Color(0xFF5CC9A0), Color(0xFF36B084), Color(0xFFCFF3E4), Color(0xFFF2672E), Color(0xFF1A5B45)),
        Skin("oliva", "skin_oliva", 6, Color(0xFFC5CC7A), Color(0xFFA3AC52), Color(0xFFE9EDB9), Color(0xFFF2672E), Color(0xFF4B4F1C)),
        Skin("bronze", "skin_bronze", 7, Color(0xFFCD7F32), Color(0xFFB86B25), Color(0xFFE3A25B), Color(0xFFF2672E), Color(0xFF5B3A1A), metal = true),
        Skin("prata", "skin_prata", 8, Color(0xFFC3C8D1), Color(0xFFA9AFBA), Color(0xFFE6E9EF), Color(0xFFF2672E), Color(0xFF4A5060), metal = true),
        Skin("ouro", "skin_ouro", 9, Color(0xFFF2B01E), Color(0xFFD48A0C), Color(0xFFFFD66B), Color(0xFFF2672E), Color(0xFF7A5A1F), metal = true),
        Skin("platina", "skin_platina", 10, Color(0xFFDDE6F2), Color(0xFFBFD0E8), Color(0xFFF4F8FF), Color(0xFFF2672E), Color(0xFF4A5A78), metal = true),
    )

    /** The skin with this id. The first skin is used when the id is unknown. */
    fun byId(id: String): Skin = all.firstOrNull { it.id == id } ?: all[0]

    /** Skins a finished world can give. Worlds 1 and 2 pick one at random, worlds 7 to 10 give a metal. */
    fun pool(world: Int): List<Skin> = all.filter { it.world == world }
}

/** The skin of the mascot, for every screen. */
val LocalSkin = compositionLocalOf { Skins.all[0] }
