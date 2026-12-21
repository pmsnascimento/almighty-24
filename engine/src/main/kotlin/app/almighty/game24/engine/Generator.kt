// Makes puzzles from a seed, following the rules of each tier.
package app.almighty.game24.engine

/**
 * A puzzle ready to play: the four [cards], its [tier], the difficulty [score], the number of solutions and the
 * easiest one.
 */
class Puzzle(val cards: List<Int>, val tier: Int, val score: Int, val solutionCount: Int, val easiest: Expr)

/**
 * Builds puzzles from a seed. It builds an expression that follows the tier
 * rules and is worth exactly 24, then checks it with the real solver and the
 * difficulty score. No stored puzzle list.
 */
class Generator(seed: Long, private val maxTries: Int = 2500) {
    private val rnd = Rng(seed)
    private val recent = ArrayDeque<List<Int>>()
    private val rated = HashMap<List<Int>, Difficulty.Result?>()

    /** Makes the next puzzle for a tier. Tries many builds and keeps the one closest to the tier rules. */
    fun next(tierId: Int): Puzzle {
        val tier = Tier.of(tierId)
        if (tier.sampled) return nextFromPool(tier)
        var best: Puzzle? = null
        var bestGap = Int.MAX_VALUE
        repeat(maxTries) {
            val cards = (construct(tier) ?: return@repeat).leaves().sorted()
            if (cards.any { it == 24 } || cards in recent) return@repeat
            val d = Difficulty.of(cards.toIntArray()) ?: return@repeat
            val gap = when {
                d.score < tier.scoreMin -> tier.scoreMin - d.score
                d.score > tier.scoreMax -> d.score - tier.scoreMax
                d.solutionCount < tier.minSolutions -> 1
                else -> 0
            }
            val p = Puzzle(rnd.shuffled(cards), tier.id, d.score, d.solutionCount, d.easiest)
            if (gap == 0) return remember(p, cards)
            if (gap < bestGap) { best = p; bestGap = gap }
        }
        val p = best ?: error("generator found no puzzle for tier $tierId")
        return remember(p, p.cards.sorted())
    }

    /**
     * Rare tiers: draw random cards and keep the first set the solver rates inside the band.
     * Nothing is stored. If the draws fail, a full scan of the card range is the safe fallback.
     */
    private fun nextFromPool(tier: Tier): Puzzle {
        repeat(MAX_DRAWS) {
            val cards = List(4) { rnd.nextInt(tier.minCard, tier.maxCard + 1) }.sorted()
            if (cards.any { it == 24 } || cards in recent) return@repeat
            val d = rated.getOrPut(cards) { Difficulty.of(cards.toIntArray()) } ?: return@repeat
            if (d.score in tier.scoreMin..tier.scoreMax && d.solutionCount >= tier.minSolutions) {
                return remember(Puzzle(rnd.shuffled(cards), tier.id, d.score, d.solutionCount, d.easiest), cards)
            }
        }
        val pool = poolFor(tier)
        check(pool.isNotEmpty()) { "empty pool for tier ${tier.id}" }
        val window = minOf(20, pool.size / 2)
        val fresh = pool.filter { it.first !in recent.takeLast(window) }
        val (cards, d) = fresh[rnd.nextInt(fresh.size)]
        return remember(Puzzle(rnd.shuffled(cards), tier.id, d.score, d.solutionCount, d.easiest), cards)
    }

    /** Keeps the last 20 puzzles, so the same cards do not come twice in a row. */
    private fun remember(p: Puzzle, key: List<Int>): Puzzle {
        recent.addLast(key)
        if (recent.size > 20) recent.removeFirst()
        return p
    }

    /** Starts a build of a calculation worth 24, with a random shape for the four numbers. */
    private fun construct(t: Tier): Expr? {
        val shape = if (t.allowPairShape && rnd.nextInt(100) < 45) 22 else if (rnd.nextBoolean()) 13 else 31
        return build(Solver.TARGET, 4, t, shape, top = true)
    }

    // shape: 13 = (1 leaf, 3 leaves), 31, 22. Only used at the top split.
    private fun build(value: Frac, leaves: Int, t: Tier, shape: Int, top: Boolean = false): Expr? {
        if (leaves == 1) {
            if (!value.isInt) return null
            val n = value.num
            return if (n in t.minCard..t.maxCard) Expr.Leaf(n.toInt()) else null
        }
        if (!top) {
            if (value.isNegative && !t.allowNegative) return null
            if (!value.isInt && !t.allowFraction) return null
            if (Math.abs(value.num) > 200 || value.den > 12) return null
        }
        val op = t.ops[rnd.nextInt(t.ops.size)]
        val (kl, kr) = when (leaves) {
            4 -> when (shape) { 13 -> 1 to 3; 31 -> 3 to 1; else -> 2 to 2 }
            3 -> if (rnd.nextBoolean()) 1 to 2 else 2 to 1
            else -> 1 to 1
        }
        val (x, y) = operands(op, value, kl, kr, t) ?: return null
        val l = build(x, kl, t, 0) ?: return null
        val r = build(y, kr, t, 0) ?: return null
        return Expr.Bin.of(op, l, r)
    }

    /** A random value for one side of an operation. Fractions only appear in the highest tiers. */
    private fun candidate(k: Int, t: Tier): Frac {
        if (k == 1) return Frac.of(rnd.nextInt(t.minCard, t.maxCard + 1))
        if (t.allowFraction && rnd.nextInt(100) < 35) {
            val d = rnd.nextInt(2, 5)
            return Frac.of(rnd.nextInt(1, 6 * d).toLong(), d.toLong())
        }
        return Frac.of(rnd.nextInt(2, 50))
    }

    /** Finds the two values that give [value] with [op]. Returns null for useless pairs like x1 or +0. */
    private fun operands(op: Op, value: Frac, kl: Int, kr: Int, t: Tier): Pair<Frac, Frac>? {
        val one = Frac.of(1)
        val x: Frac
        val y: Frac
        when (op) {
            Op.ADD -> { x = candidate(kl, t); y = value - x }
            Op.SUB -> { y = candidate(kr, t); x = value + y }
            Op.MUL -> { x = candidate(kl, t); y = (value / x) ?: return null }
            Op.DIV -> { y = candidate(kr, t); x = value * y }
        }
        if (op == Op.MUL && (x == one || y == one)) return null
        if (op == Op.DIV && y == one) return null
        if (op == Op.ADD && (x == Frac.ZERO || y == Frac.ZERO)) return null
        if (op == Op.SUB && y == Frac.ZERO) return null
        return x to y
    }

    companion object {
        private const val MAX_DRAWS = 6000

        private val pools = HashMap<Int, List<Pair<List<Int>, Difficulty.Result>>>()

        /** All card sets of a rare tier, found once and kept. Slow, so it is only the last resort. */
        @Synchronized
        private fun poolFor(t: Tier) = pools.getOrPut(t.id) {
            val out = ArrayList<Pair<List<Int>, Difficulty.Result>>()
            for (a in t.minCard..t.maxCard) for (b in a..t.maxCard) for (c in b..t.maxCard) for (d in c..t.maxCard) {
                if (a == 24 || d == 24) continue
                val r = Difficulty.of(intArrayOf(a, b, c, d)) ?: continue
                if (r.score in t.scoreMin..t.scoreMax && r.solutionCount >= t.minSolutions) out += listOf(a, b, c, d) to r
            }
            out
        }
    }
}
