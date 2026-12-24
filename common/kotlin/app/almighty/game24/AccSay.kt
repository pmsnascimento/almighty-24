// What the cockatiel says when something is put on, taken off, or everything is taken off.
package app.almighty.game24

import kotlin.random.Random

/**
 * Lines for the wardrobe. There are dozens for each accessory: general lines, lines for the place of the body (head, face,
 * neck, wing), lines for its season and its own line. The name of the accessory is put into the line, with the right
 * little word in Portuguese (o, a, os, as). The same lines and rules are used in the Windows app (`acc_say.rs`).
 */
object AccSay {
    /** How many general lines, place lines, season lines, take-off lines, place take-off lines and take-all-off lines exist. */
    const val WEAR = 36; const val WEAR_SLOT = 12; const val WEAR_SEASON = 4; const val OFF = 30; const val OFF_SLOT = 6; const val OFF_ALL = 40
    private val SLOT_KEY = listOf("h", "f", "n", "w")
    private val recent = ArrayDeque<String>()

    /** Keys of every wear line for this accessory. */
    fun wearKeys(id: Int): List<String> {
        val slot = Accessories.slotOf(id)?.ordinal ?: 0
        val sea = Accessories.seasonOf(id)
        return (1..WEAR).map { "wsay_$it" } + (1..WEAR_SLOT).map { "wsay_${SLOT_KEY[slot]}_$it" } +
            (if (sea != null) (1..WEAR_SEASON).map { "wsay_s_${sea}_$it" } else emptyList()) + "acc_say_$id"
    }
    /** Keys of every take-off line for this accessory. */
    fun offKeys(id: Int): List<String> {
        val slot = Accessories.slotOf(id)?.ordinal ?: 0
        return (1..OFF).map { "osay_$it" } + (1..OFF_SLOT).map { "osay_${SLOT_KEY[slot]}_$it" }
    }
    /** Keys of every take-all-off line. */
    fun offAllKeys(): List<String> = (1..OFF_ALL).map { "oall_$it" }

    /** A line for putting [id] on. */
    fun wear(t: Texts, id: Int, male: Boolean, rnd: Random = Random): String = say(t, wearKeys(id), id, male, rnd)
    /** A line for taking [id] off. */
    fun off(t: Texts, id: Int, male: Boolean, rnd: Random = Random): String = say(t, offKeys(id), id, male, rnd)
    /** A line for taking everything off. */
    fun offAll(t: Texts, male: Boolean, rnd: Random = Random): String = say(t, offAllKeys(), 0, male, rnd)

    private fun say(t: Texts, keys: List<String>, id: Int, male: Boolean, rnd: Random): String {
        val fresh = keys.filter { it !in recent }.ifEmpty { keys }
        val key = fresh[rnd.nextInt(fresh.size)]
        recent.addLast(key); while (recent.size > 10) recent.removeFirst()
        val text = fill(t, t.get(key), id)
        return if (male && t.lang == "pt") app.almighty.game24.engine.Phrases.masculine(text) else text
    }

    /** The name of the accessory with its little word: "o gorro de Natal", or "the Santa hat". */
    fun fill(t: Texts, line: String, id: Int): String {
        if (id == 0 || !line.contains('{')) return line
        val raw = t.get("acc_$id")
        val first = raw.substringBefore(' ')
        val name = if (t.lang != "en" || first !in KEEP) raw.replaceFirstChar { it.lowercase() } else raw
        val (o, d, n) = if (t.lang == "pt") when (t.get("acc_g_$id")) { "f" -> Triple("a", "da", "na"); "mp" -> Triple("os", "dos", "nos"); "fp" -> Triple("as", "das", "nas"); else -> Triple("o", "do", "no") }
            else if (t.lang == "es") when (t.get("acc_g_$id")) { "f" -> Triple("la", "de la", "en la"); "mp" -> Triple("los", "de los", "en los"); "fp" -> Triple("las", "de las", "en las"); else -> Triple("el", "del", "en el") }
            else if (t.lang == "fr") {
                // "le", "la", "l'" before a vowel or a mute h, "les" for plurals.
                val g = t.get("acc_g_$id")
                val vowel = name.firstOrNull()?.let { it in "aeiouyàâäéèêëîïôöûüœh" } == true && !name.startsWith("haut") && !name.startsWith("houx")
                when { g == "mp" || g == "fp" -> Triple("les", "des", "dans les"); vowel -> Triple("l'", "de l'", "dans l'"); g == "f" -> Triple("la", "de la", "dans la"); else -> Triple("le", "du", "dans le") }
            }
            else Triple("the", "the", "the")
        fun join(a: String) = if (a.endsWith("'")) "$a$name" else "$a $name"
        val one = join(o)
        return line.replace("{O}", one.replaceFirstChar { it.uppercase() }).replace("{o}", one).replace("{do}", join(d)).replace("{no}", join(n))
    }
    /** English first words that keep their capital letter. */
    private val KEEP = setOf("Santa", "Christmas", "Carnival", "Easter", "St", "King's", "Dad's", "Cupid's", "New")
}
