package app.almighty.game24

import app.almighty.game24.engine.Cat
import app.almighty.game24.engine.Phrases
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The Spanish texts are read from the resource files; they must be as complete as the Portuguese ones. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class SpanishTest {
    @Test fun spanishTextsHaveEveryKeyOfPortuguese() {
        val es = Texts("es")
        val keys = Strings.load("pt").keys
        assertTrue(keys.size > 900)
        for (k in keys) assertTrue(es.get(k).isNotBlank() && es.get(k) != k, "missing Spanish text $k")
        assertEquals(keys, Strings.load("es").keys)
    }

    @Test fun spanishPhrasesWork() {
        Texts("es")
        val ph = Phrases("es")
        assertTrue(ph.total() >= 100_000, "total ${ph.total()}")
        for (c in Cat.entries) repeat(50) { assertTrue(ph.say(c, "la suma").isNotBlank()) }
        repeat(20) { assertTrue("la multiplicación" in Phrases("es").say(Cat.Help, "la multiplicación")) }
    }
}
