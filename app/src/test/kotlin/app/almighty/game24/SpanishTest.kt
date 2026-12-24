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
    @Test fun extraLanguagesHaveEveryKeyOfPortuguese() {
        val keys = Strings.load("pt").keys
        assertTrue(keys.size > 900)
        for (lang in listOf("es", "fr")) {
            val t = Texts(lang)
            for (k in keys) assertTrue(t.get(k).isNotBlank() && t.get(k) != k, "missing $lang text $k")
            assertEquals(keys, Strings.load(lang).keys)
        }
    }

    @Test fun extraLanguagePhrasesWork() {
        for (lang in listOf("es", "fr")) {
            Texts(lang)
            val ph = Phrases(lang)
            assertTrue(ph.total() >= 100_000, "$lang total ${ph.total()}")
            for (c in Cat.entries) repeat(50) { assertTrue(ph.say(c, "la suma").isNotBlank()) }
            repeat(20) { assertTrue("la multiplicación" in Phrases(lang).say(Cat.Help, "la multiplicación")) }
        }
    }
}
