// Rates how hard a puzzle is, using the solutions the solver finds.
package app.almighty.game24.engine

/** Difficulty score of a puzzle, computed from its real solutions. Higher is harder. */
object Difficulty {
    /** Result of rating a puzzle: the score, how many different solutions exist, and the easiest one. */
    class Result(val score: Int, val solutionCount: Int, val easiest: Expr)

    /** Mental effort of one solution. Harder operations, fractions, negatives and big numbers cost more. */
    fun cost(e: Expr): Int {
        var c = 0
        for (n in e.nodes()) {
            c += when (n.op) {
                Op.ADD -> 1
                Op.SUB -> 2
                Op.MUL -> 3
                Op.DIV -> 5
            }
            if (!n.value.isInt) c += 8
            if (n.value.isNegative) c += 3
            if (Math.abs(n.value.num) > 100) c += 2
        }
        for (l in e.leaves()) if (l > 10) c += 1
        if (e is Expr.Bin && e.left is Expr.Bin && e.right is Expr.Bin) c += 2
        return c
    }

    /** Extra score when a puzzle has very few solutions, because it is harder to find them. */
    private fun scarcity(count: Int) = when {
        count <= 1 -> 6
        count == 2 -> 4
        count <= 4 -> 2
        else -> 0
    }

    /** Null when the numbers cannot make 24. */
    fun of(numbers: IntArray): Result? {
        val sols = Solver.solutions(numbers)
        if (sols.isEmpty()) return null
        val easiest = sols.minBy { cost(it) }
        return Result(cost(easiest) + scarcity(sols.size), sols.size, easiest)
    }
}
