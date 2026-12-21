// Exhaustive search for the solutions that make 24 from a set of cards.
package app.almighty.game24.engine

/** Exhaustive solver. Four numbers are tiny, so a full search is fast. */
object Solver {
    val TARGET: Frac = Frac.of(24)

    /** All distinct solutions (by canonical form) that combine every atom exactly once. */
    fun solutions(atoms: List<Expr>, target: Frac = TARGET): List<Expr> {
        val found = LinkedHashMap<String, Expr>()
        search(atoms, target, found)
        return found.values.toList()
    }

    /** Same as above for plain card numbers. */
    fun solutions(numbers: IntArray): List<Expr> = solutions(numbers.map { Expr.Leaf(it) })

    /** True when the cards can still make 24. */
    fun isSolvable(atoms: List<Expr>): Boolean = firstMatch(atoms) != null

    /** The first solution found, or null. Stops early, so it is faster than a full search. */
    private fun firstMatch(atoms: List<Expr>): Expr? {
        val found = LinkedHashMap<String, Expr>()
        search(atoms, TARGET, found, stopAtFirst = true)
        return found.values.firstOrNull()
    }

    /** Tries every pair of cards with every operation, then continues with the smaller list. */
    private fun search(
        items: List<Expr>,
        target: Frac,
        out: MutableMap<String, Expr>,
        stopAtFirst: Boolean = false,
    ) {
        if (items.size == 1) {
            val e = items[0]
            if (e.value == target) out.putIfAbsent(e.canonical(), e)
            return
        }
        for (i in items.indices) {
            for (j in i + 1 until items.size) {
                val a = items[i]
                val b = items[j]
                val rest = items.filterIndexed { k, _ -> k != i && k != j }
                for (op in Op.entries) {
                    tryPair(op, a, b, rest, target, out, stopAtFirst)
                    if (!op.commutative) tryPair(op, b, a, rest, target, out, stopAtFirst)
                    if (stopAtFirst && out.isNotEmpty()) return
                }
            }
        }
    }

    /** Combines [a] and [b] with [op] and searches again with the result in place of the pair. */
    private fun tryPair(
        op: Op, a: Expr, b: Expr, rest: List<Expr>, target: Frac,
        out: MutableMap<String, Expr>, stopAtFirst: Boolean,
    ) {
        val n = Expr.Bin.of(op, a, b) ?: return
        search(rest + n, target, out, stopAtFirst)
    }
}
