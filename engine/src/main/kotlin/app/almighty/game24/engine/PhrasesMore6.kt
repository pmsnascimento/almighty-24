// More messages (round 5): every category brought to the same size. Added after the lists in Phrases.kt, PhrasesMore.kt, PhrasesMore2.kt and PhrasesMore3.kt PhrasesMore4.kt and PhrasesMore5.kt.
package app.almighty.game24.engine

/** Extra parts for each category and language. The same texts are in levels/packs/base.json. */
internal object PhrasesMore6 {
    val PT: Map<Cat, Pack> = mapOf(
        Cat.TabStreak to Pack(listOf(), listOf(), listOf("Que sorte tem a tabuada contigo!", "Piu de espanto!")),
        Cat.TabHint to Pack(listOf("Dica: 6 × 6 = 36, seis filas de seis.", "Dica: 8 × 4 = 32 e 4 × 8 = 32, a mesma conta virada."), listOf(), listOf()),
        Cat.TabThink to Pack(listOf(), listOf(), listOf()),
    )

    val EN: Map<Cat, Pack> = mapOf(
        Cat.TabStreak to Pack(listOf(), listOf(), listOf()),
        Cat.TabHint to Pack(listOf("Hint: 6 × 6 = 36, six rows of six.", "Hint: 8 × 4 = 32 and 4 × 8 = 32, the same sum turned around."), listOf(), listOf()),
        Cat.TabThink to Pack(listOf("Hm, let me count..."), listOf("The numbers are taking their time.", "I'm counting with my wings."), listOf("Almost there.")),
    )
}
