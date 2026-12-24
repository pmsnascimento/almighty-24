package app.almighty.game24

import org.junit.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Checks the moving effects behind the cockatiel. */
class FxTest {
    /** Counts what an effect draws. */
    private class Count : Pen {
        var n = 0; var sum = 0f
        override fun dot(x: Float, y: Float, r: Float, rgb: Int, a: Float) { n++; sum += x + y + r }
        override fun seg(x1: Float, y1: Float, x2: Float, y2: Float, w: Float, rgb: Int, a: Float) { n++; sum += x1 + y1 + x2 + y2 }
        override fun ring(x: Float, y: Float, r: Float, w: Float, rgb: Int, a: Float) { n++; sum += x + y + r }
    }

    @Test
    fun effectNumbersArePinned() {
        // The same values are pinned in the Windows test, so both apps draw the same.
        val got = listOf(0 to 0, 1 to 2, 7 to 3, 13 to 4, 27 to 1).map { (i, k) -> (Fx.rnd(i, k) * 1000f).toInt() }
        assertEquals(listOf(0, 903, 412, 192, 786), got)
    }

    @Test
    fun everyEffectDrawsAndMoves() {
        for (kind in Fx.kinds) {
            val a = Count().also { Fx.draw(kind, 0.1f, it) }
            val b = Count().also { Fx.draw(kind, 0.4f, it) }
            assertTrue(a.n > 0 && b.n > 0, "$kind draws something")
            assertTrue(a.sum != b.sum, "$kind moves")
        }
    }

    @Test
    fun effectsRepeatWithoutAJump() {
        for (kind in Fx.kinds) {
            val a = Count().also { Fx.draw(kind, 0f, it) }
            val b = Count().also { Fx.draw(kind, 1f, it) }
            assertEquals(a.n, b.n, "$kind has the same items at the loop ends")
            assertEquals(a.sum, b.sum, 0.5f, "$kind is the same at the loop ends")
        }
    }

    @Test
    fun accessoriesWithEffectsAreRead() {
        val kinds = Accessories.all.filter { it.fx != null }.associate { it.id to it.fx }
        assertEquals(mapOf(141 to "fire", 164 to "bubbles", 166 to "stars", 168 to "snow", 187 to "rain", 188 to "leaves"), kinds)
    }
}
