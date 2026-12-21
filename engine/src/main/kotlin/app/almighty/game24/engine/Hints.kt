// Help levels: from "look at this operation" to "combine these two cards with this operator".
package app.almighty.game24.engine

/** A help for the player. Each level tells a little more, but never the whole answer. */
sealed interface Hint {
    /** Level 1: only the kind of operation to look at. */
    data class Family(val op: Op) : Hint

    /** Level 2: two cards (slot numbers) to combine. */
    data class Pair(val a: Int, val b: Int) : Hint

    /** Level 3: the two cards and the operator. The player still makes the move. */
    data class Step(val a: Int, val b: Int, val op: Op) : Hint

    /** The cards on the table can no longer make 24. */
    data object Undo : Hint
}

/** Hints never show the full solution, only the next step. */
object Hints {
    /** Finds the next step of the easiest solution for the cards on the table, at help [level] 1 to 3. */
    fun next(game: Game, level: Int): Hint {
        val slots = game.cards
        val atoms = slots.filterNotNull()
        val solutions = Solver.solutions(atoms)
        if (solutions.isEmpty()) return Hint.Undo
        val best = solutions.minBy { Difficulty.cost(it) }
        val node = best.nodes().first { n -> atoms.any { it === n.left } && atoms.any { it === n.right } }
        val a = slots.indexOfFirst { it === node.left }
        val b = slots.indexOfFirst { it === node.right }
        return when (level.coerceIn(1, 3)) {
            1 -> Hint.Family(node.op)
            2 -> Hint.Pair(a, b)
            else -> Hint.Step(a, b, node.op)
        }
    }
}
