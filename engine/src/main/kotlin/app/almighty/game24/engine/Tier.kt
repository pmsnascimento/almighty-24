// Difficulty tiers: which rules each world of the game uses to make puzzles.
package app.almighty.game24.engine

/**
 * Rules of one difficulty tier. A higher tier allows more kinds of arithmetic
 * and harder combinations. The generator builds puzzles that follow these rules.
 */
data class Tier(
    val id: Int,
    val ops: List<Op>,
    val minCard: Int,
    val maxCard: Int,
    val allowNegative: Boolean,
    val allowFraction: Boolean,
    val allowPairShape: Boolean,
    val minSolutions: Int,
    val scoreMin: Int,
    val scoreMax: Int,
    /** Rare, hard puzzles: draw random cards and keep those the solver rates inside the band. */
    val sampled: Boolean = false,
) {
    companion object {
        private val AS = listOf(Op.ADD, Op.SUB)
        private val ASM = listOf(Op.ADD, Op.SUB, Op.MUL)
        private val ALL = Op.entries

        // Tiers 1 to 4 are built by the generator. Tiers 5 to 10 are rare, so cards are drawn
        // at random and kept when the solver rates them inside the band.
        val ALL_TIERS: List<Tier> = listOf(
            Tier(1, AS, 1, 12, false, false, false, 2, 0, 7),
            Tier(2, ASM, 1, 9, false, false, false, 2, 0, 10),
            Tier(3, ASM, 1, 10, false, false, true, 1, 6, 12),
            Tier(4, ALL, 1, 13, false, false, true, 1, 9, 13),
            Tier(5, ALL, 1, 13, true, false, true, 1, 12, 16, sampled = true),
            Tier(6, ALL, 1, 20, true, false, true, 1, 14, 17, sampled = true),
            Tier(7, ALL, 1, 20, true, false, true, 1, 17, 20, sampled = true),
            Tier(8, ALL, 1, 20, true, false, true, 1, 20, 24, sampled = true),
            Tier(9, ALL, 1, 20, true, true, true, 1, 31, 34, sampled = true),
            Tier(10, ALL, 1, 20, true, true, true, 1, 35, 60, sampled = true),
        )

        val COUNT: Int get() = ALL_TIERS.size
        /** The tier with this id (1 to 10). Ids outside the range are moved to the nearest valid one. */
        fun of(id: Int): Tier = ALL_TIERS[(id - 1).coerceIn(0, ALL_TIERS.size - 1)]
    }
}
