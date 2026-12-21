// Worlds, eggs and games: how the levels are laid out.
package app.almighty.game24

/** One egg: the cockatiel inside and how many games it holds. */
class EggDef(val skin: Skin, val games: Int)

/**
 * A world is a row of eggs, an egg is a set of games. The eggs come from the cockatiel skins of
 * that world, so a new skin with a world number adds an egg. A world with one skin (the metals)
 * has one big egg.
 */
class WorldDef(val tier: Int, val nameKey: String, val eggs: List<EggDef>) {
    val games: Int = eggs.sumOf { it.games }

    /** Index of the egg that holds this game (levels start at 1). */
    fun eggOf(level: Int): Int {
        var left = level
        eggs.forEachIndexed { i, e -> if (left <= e.games) return i else left -= e.games }
        return eggs.lastIndex
    }

    /** Number of the first game of an egg (games are counted from 1 across the whole world). */
    fun firstLevel(egg: Int): Int = eggs.take(egg).sumOf { it.games } + 1
}

/** All worlds of the game, built from the cockatiel skins. */
object Worlds {
    private const val GAMES_IN_SMALL_EGG = 6
    private const val GAMES_IN_BIG_EGG = 12

    val all: List<WorldDef> = (1..10).map { t ->
        val skins = Skins.all.filter { it.world == t }
        val size = if (skins.size > 1) GAMES_IN_SMALL_EGG else GAMES_IN_BIG_EGG
        WorldDef(t, "world_$t", skins.map { EggDef(it, size) })
    }

    /** The world for a tier. Numbers outside the range are moved to the nearest world. */
    fun of(tier: Int): WorldDef = all[(tier - 1).coerceIn(0, all.lastIndex)]
    const val SEEDS_PER_GAME = 3

    /** Number of an egg in the whole list of levels, from 1. */
    fun eggNumber(tier: Int, egg: Int): Int = all.take(tier - 1).sumOf { it.eggs.size } + egg + 1

    /** Level number of the egg that holds this skin, or 0 for the first cockatiel. */
    fun numberOfSkin(id: String): Int = all.firstNotNullOfOrNull { w -> w.eggs.indexOfFirst { it.skin.id == id }.takeIf { it >= 0 }?.let { eggNumber(w.tier, it) } } ?: 0
}
