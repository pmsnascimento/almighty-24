package app.almighty.game24.engine

/** Prints tiers and phrases as JSON. Used to build levels/packs/base.json from the code. */
private fun q(s: String) = "\"" + s.replace("\\", "\\\\").replace("\"", "\\\"") + "\""
private fun list(l: List<String>) = l.joinToString(",", "[", "]") { q(it) }

fun main() {
    val tiers = Tier.ALL_TIERS.joinToString(",") { t ->
        """{"id":${t.id},"ops":${list(t.ops.map { it.name.lowercase() })},"cards":[${t.minCard},${t.maxCard}],"negative":${t.allowNegative},"fraction":${t.allowFraction},"pairShape":${t.allowPairShape},"minSolutions":${t.minSolutions},"band":[${t.scoreMin},${t.scoreMax}],"sampled":${t.sampled}}"""
    }
    val phrases = listOf("pt" to Phrases.PT, "en" to Phrases.EN).joinToString(",") { (lang, m) ->
        q(lang) + ":{" + m.entries.joinToString(",") { (c, p) ->
            q(c.name.lowercase()) + """:{"openers":${list(p.openers)},"middles":${list(p.middles)},"closers":${list(p.closers)}}"""
        } + "}"
    }
    java.io.PrintStream(java.io.FileOutputStream(java.io.FileDescriptor.out), true, "UTF-8").println("""{"tiers":[$tiers],"phrases":{$phrases}}""")
}
