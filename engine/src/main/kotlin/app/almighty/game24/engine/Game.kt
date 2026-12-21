// State of one puzzle: the cards on the grid, the moves made and undo.
package app.almighty.game24.engine

/**
 * State of one puzzle on the 2 x 2 grid. A move takes card [a], card [b] and an
 * operator. The result stays on slot [b], slot [a] becomes empty.
 */
class Game(val puzzle: List<Int>) {
    private val start: List<Expr?> = puzzle.map { Expr.Leaf(it) }
    private var slots: List<Expr?> = start
    private val history = ArrayList<List<Expr?>>()

    val cards: List<Expr?> get() = slots
    val remaining: Int get() = slots.count { it != null }
    val moves: Int get() = history.size
    val canUndo: Boolean get() = history.isNotEmpty()
    val finished: Boolean get() = remaining == 1
    val won: Boolean get() = finished && slots.firstNotNullOf { it }.value == Solver.TARGET

    /** Returns false (and changes nothing) for an invalid move. */
    fun apply(a: Int, b: Int, op: Op): Boolean {
        if (finished || a == b) return false
        val x = slots.getOrNull(a) ?: return false
        val y = slots.getOrNull(b) ?: return false
        val r = Expr.Bin.of(op, x, y) ?: return false
        history += slots
        slots = slots.mapIndexed { i, c -> if (i == a) null else if (i == b) r else c }
        return true
    }

    /** Takes back the last move. Returns false when there is nothing to undo. */
    fun undo(): Boolean {
        if (history.isEmpty()) return false
        slots = history.removeAt(history.lastIndex)
        return true
    }

    /** Goes back to the start position and forgets all moves. */
    fun restart() {
        history.clear()
        slots = start
    }

    /** Text of the finished expression, for a win message. */
    fun expression(): String? = if (finished) slots.firstNotNullOf { it }.toString() else null
}
