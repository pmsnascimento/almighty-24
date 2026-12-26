// Short encouraging messages the mascot says during the game, in Portuguese and English.
package app.almighty.game24.engine

import kotlin.random.Random

/** The moments of the game that have their own messages. */
enum class Cat { Start, Good, Curious, End, Win, Help, Undo, Think, TabStart, TabGood, TabBad, TabStreak, TabThink, TabChat, TabMilestone, Idea, TabHint, Nudge, Again }

/** A sentence is an opener, a middle and a closer. Many small lists give thousands of different messages. */
class Pack(val openers: List<String>, val middles: List<String>, val closers: List<String>) {
    val size: Int get() = openers.size * maxOf(1, middles.size) * maxOf(1, closers.size)
    /** The message number [i] from this pack, made of one opener, one middle and one closer. */
    fun at(i: Int): String {
        val o = openers[i % openers.size]
        val m = if (middles.isEmpty()) "" else middles[(i / openers.size) % middles.size]
        val c = if (closers.isEmpty()) "" else closers[(i / (openers.size * maxOf(1, middles.size))) % closers.size]
        return "$o $m $c".trim().replace(Regex(" +"), " ")
    }
}

/**
 * Encouragement and feedback for the player, never judging. Text is picked at random and
 * the last few messages are not repeated. [lang] is "pt", "en" or another language read from a file (see [loader]).
 */
class Phrases(private val lang: String, private val rnd: Random = Random.Default, private val male: Boolean = false) {
    private val recent = ArrayDeque<Pair<Cat, Int>>()

    /** The messages for [cat] in the chosen language. */
    private fun pack(cat: Cat): Pack = when (lang) { "pt" -> PT.getValue(cat); "en" -> EN.getValue(cat); else -> extra(lang)?.get(cat) ?: EN.getValue(cat) }

    /** How many different messages exist for [cat]. */
    fun count(cat: Cat) = pack(cat).size
    /** How many different messages exist in all categories. */
    fun total() = Cat.entries.sumOf { count(it) }

    /** [arg] is the operation name, used by the help message. */
    fun say(cat: Cat, arg: String = ""): String {
        val p = pack(cat)
        var i: Int
        do { i = rnd.nextInt(p.size) } while ((cat to i) in recent && p.size > 8)
        recent.addLast(cat to i); if (recent.size > 12) recent.removeFirst()
        return boy(p.at(i).replace("{op}", arg))
    }

    /** Changes the text to the masculine form when the mascot is a boy (Portuguese only). */
    private fun boy(text: String) = if (male && lang == "pt") masculine(text) else text

    /** Only the short exclamation of a category, for places where the full sentence would not fit (like the times table). */
    fun opener(cat: Cat): String = boy(pack(cat).openers.random(rnd))

    companion object {
        private val MASCULINE = listOf(
            "orgulhosa" to "orgulhoso", "curiosa" to "curioso", "Pronta para" to "Pronto para", "estou pronta" to "estou pronto", "toda contente" to "todo contente",
            "A caturra mais feliz" to "O caturro mais feliz", "Até a caturra" to "Até o caturro",
        )

        /** The words a girl cockatiel says about herself, in their boy form (European Portuguese). */
        fun masculine(text: String): String = MASCULINE.fold(text) { s, (f, m) -> s.replace(f, m) }

        private val PT_BASE: Map<Cat, Pack> = mapOf(
            Cat.Start to Pack(
                listOf("Olá!", "Boas!", "Piu piu!", "Cá estás tu!", "Que bom ver-te!", "Já cheguei!", "Asinhas prontas!", "Chegou a hora!", "Aqui estou eu!", "Pronta para brincar!", "Que dia bonito para jogar!", "Ora viva!", "Chegaste mesmo a tempo!", "Mãos à obra!", "Toca a brincar!", "Hoje vai ser bom!", "Venha daí!"),
                listOf("Tens quatro números à tua frente.", "Faz 24 com todas elas.", "O 24 anda escondido por aqui.", "Cada número só se usa uma vez.", "Podes somar, subtrair, multiplicar e dividir.", "Há sempre um caminho para o 24.", "Os números estão de bom humor.", "Vou ficar aqui no poleiro a ver.", "Esta é daquelas boas.", "Já viste os números?", "Junta dois números de cada vez.", "Pensa com calma.", "Há mais do que uma maneira de lá chegar.", "Os números gostam de brincar às escondidas.", "Cada tentativa é uma descoberta.", "Experimenta as contas que quiseres.", "Começa pelo número que mais gostares.", "Este 24 vai ser fácil de achar.", "O segredo está em tentar."),
                listOf("Eu fico a ver.", "Ao teu ritmo.", "Tu consegues.", "Diverte-te!", "Boa sorte!", "Conta comigo.", "Estou aqui ao teu lado.", "Quando quiseres.", "Começa por onde te apetecer.", "Piu!", "Vai correr tudo bem.", "Estou a torcer por ti.", "Depois conta-me como foi.", "Se precisares, há uma ajudinha.", "Devagar se vai ao longe.", "Vai ser giro.", "Toca a pensar!", "Mexe nos números à vontade.", "A resposta é toda tua.")
            ),
            Cat.Good to Pack(
                listOf("Boa!", "Muito bem!", "Isso!", "Isso mesmo!", "Ora aí está!", "Bravo!", "Que bom!", "Gostei!", "Excelente!", "Espetacular!", "Brilhante!", "Perfeito!", "Que maravilha!", "Ena!", "Uau!", "Boa jogada!", "Bela jogada!", "Está a correr bem!", "Piu piu!", "Viva!", "Grande ideia!", "Tens jeito!", "Que talento!", "Ai que bom!", "Maravilha!", "Muito giro!", "Certeiro!", "É isso mesmo!", "Isso é que é!", "Assim é que é!"),
                listOf("Estás no bom caminho.", "O 24 está mais perto.", "Cada vez mais perto.", "Essa conta ajuda muito.", "Gosto desse resultado.", "Está tudo a encaixar.", "Isso vai dar 24.", "Boa escolha de números.", "Já se vê o 24 ao longe.", "Estás a pensar bem.", "Tens boa cabeça.", "Esse número é muito útil.", "Os números concordam contigo.", "Essa vi eu logo!", "Isso é ter olho para os números.", "Tens faro para isto.", "Tens a cabeça bem afiada.", "Esta jogada tem estilo.", "Já cheira a 24.", "O 24 já ouve os teus passos.", "Os números estão do teu lado.", "Isso é que foi pensar.", "Foi bem apanhada.", "Que raciocínio tão bonito.", "Está a ficar giro.", "Já só falta um bocadinho.", "Estás a fazer isto como deve ser.", "Foi mesmo em cheio.", "Até me arrepiaram as penas.", "Que conta tão bem arrumada."),
                listOf("Continua!", "Mais uma!", "Vai em frente!", "Assim mesmo!", "Continua assim!", "Força!", "Piu!", "Tu consegues!", "Estou toda contente!", "Falta pouco!", "Quase lá!", "Agora é contigo!", "Com coragem!", "Eu aplaudo daqui!", "Sempre a subir!", "Ainda vais mais longe!", "Quero ver o resto!", "Toca a seguir!", "Que bom é ver-te jogar!", "Estou a gostar muito!", "Que orgulho!", "Mãos à obra!", "É só mais um passinho.", "Continua assim!")
            ),
            Cat.Curious to Pack(
                listOf("Hmm, interessante!", "Olha, olha!", "Vejamos...", "Pensa comigo.", "Boa tentativa!", "Ora, ora!", "Espera lá!", "Que giro!", "Piu?", "Deixa ver...", "Já sei!", "Boa ideia!", "Estou curiosa!", "Ora bem...", "Humm!", "Isto está a ficar interessante!", "Pois!", "Vamos a isto!", "Que interessante!", "Olha só!"),
                listOf("Vamos descobrir outro caminho.", "Há mais do que uma maneira de chegar ao 24.", "O 24 gosta de ser procurado.", "Experimenta olhar para os números de outra maneira.", "Um passinho atrás e fica tudo claro.", "Os números têm um segredo à espera de ti.", "Cada tentativa mostra um bocadinho do caminho.", "Isto também se resolve de outra forma.", "O 24 mudou de sítio.", "Que tal juntar outros dois números?", "Há um caminho giro à tua espera.", "Os números gostam de brincar às escondidas.", "Já descobriste uma conta nova.", "Vamos mudar de ideia, só um bocadinho.", "A seguir vem uma boa ideia.", "Experimenta outra ordem.", "O desfazer é um grande amigo.", "Tens boa cabeça para descobrir isto.", "Cada conta nova mostra mais um pedacinho do caminho.", "Experimenta trocar os números de lugar."),
                listOf("Eu ajudo.", "Desfazer é de graça!", "Estou contigo.", "Tu consegues.", "Vai ser giro!", "Ao teu ritmo.", "Piu!", "Já lá vamos.", "Avança!", "Tenta outra conta!", "Que bom explorar!", "Conta comigo.", "Vamos a isso!", "Pensa à tua maneira.", "Vais ver que sai.", "Boa sorte, piu!", "Devagar se vai ao longe.", "Com calma e carinho.", "Vamos a isso!", "Eu estou aqui."),
            ),
            Cat.End to Pack(
                listOf("Quase lá!", "Foi por um triz!", "Boa tentativa!", "Estás pertinho!", "Que bom jogo!", "Vamos outra vez?", "Piu, piu!", "Estiveste perto!", "Gostei de ver!", "Bela tentativa!", "Já falta pouco!", "Boa luta!", "Estás a aprender!", "Que aventura!", "Isto está a ficar bom!", "Vamos de novo!", "Foi giro!", "Que bela jogada!"),
                listOf("O 24 está mesmo ali ao lado.", "Mais uma vez e o 24 aparece.", "Já descobriste um caminho que quase chega.", "Cada tentativa deixa-te mais perto.", "Os números ainda guardam um segredo.", "Já conheces mais um caminho.", "A tua cabeça está cada vez mais afiada.", "Com os mesmos números há outro caminho.", "Os números adoram ser misturados outra vez.", "A próxima vai ser a boa.", "O 24 está a espreitar.", "Boas ideias, estas!", "Deste uma volta valente aos números.", "Tens jeito, é só mais um bocadinho.", "Aprender é isto mesmo.", "Já só falta mesmo um bocadinho.", "Os números gostam de ti."),
                listOf("Carrega em recomeçar.", "Vamos outra vez!", "Eu ajudo.", "Tu consegues!", "À terceira é de vez.", "Os números estão à tua espera.", "Recomeça com calma.", "Agora é que é!", "Toca a recomeçar!", "Piu!", "Eu fico aqui contigo.", "Mais uma e já está!", "Experimenta outra ordem.", "Outro caminho, outra aventura.", "Vais conseguir, eu sei.", "Já lá chegas.", "Mais uma volta!", "Tenta de novo."),
            ),
            Cat.Win to Pack(
                listOf("Conseguiste!", "Parabéns!", "Viva!", "Hurra!", "Que maravilha!", "Fantástico!", "Espetacular!", "Genial!", "Incrível!", "Sensacional!", "Fizeste 24!", "Ora aí está!", "Em cheio!", "Que festa!", "Foi de arrasar!", "Ganhaste!", "Isso foi de mestre!", "Que espetáculo!", "Palmas para ti!", "Acertaste em cheio!", "Que grande jogo!", "Sim senhor!", "Isto merece festa!"),
                listOf("O 24 está aqui!", "Esse 24 é todo teu.", "Encontraste o 24!", "Que boa cabeça!", "Resolveste este desafio.", "Os números estão de parabéns.", "Tens uma cabeça fantástica.", "Os números fizeram uma festa.", "Até as sementes dançaram.", "Eu quase caí do poleiro.", "Fiquei de boca aberta.", "Isso foi pensar à grande.", "Este 24 ficou muito bem feito.", "Que conta tão bonita.", "Até as penas arrepiaram.", "Estás sempre à frente.", "Isso merece uma cambalhota.", "Que jogada de mestre.", "A caturra mais feliz do mundo sou eu.", "Foi uma maravilha de ver.", "O 24 rendeu-se.", "Vou contar a todos os passarinhos.", "O ninho todo está a aplaudir.", "Vou fazer uma dança."),
                listOf("Mais um?", "Estou orgulhosa!", "Toca cá!", "Outro jogo já!", "Vem mais uma!", "Que dia feliz!", "Bate as asas!", "Estou toda contente!", "Quero mais!", "Dança comigo!", "Estás a voar!", "Estás imparável!", "Isso é que é!", "Aplausos!", "Guarda este momento!", "Que orgulho tenho em ti!", "Vamos festejar!", "Hoje é dia de festa!")
            ),
            Cat.Help to Pack(
                listOf("Dica!", "Psst!", "Olha!", "Piu!", "Uma ajuda!", "Aqui vai!", "Vê só!", "Atenção!", "Segredo!", "Espreita!", "Cá vai uma pista!", "Escuta!", "Tenho uma ideia!", "Pista!", "Já sei!", "Chega aqui!", "Ouve lá!", "Um segredinho!"),
                listOf("Tenta {op} nos números laranja.", "Usa {op} nos números laranja.", "Faz {op} com as duas laranjas.", "Experimenta {op} nos números laranja.", "Aposto em {op} nas laranjas.", "Nos números laranja, {op} dá jeito.", "Com as laranjas, faz {op}.", "Mexe nas laranjas com {op}.", "Junta as laranjas com {op}.", "O primeiro passo é {op} nas laranjas.", "Para começar, {op} nas laranjas.", "Olha para as laranjas e faz {op}.", "Os números laranja gostam de {op}.", "Dá uma volta às laranjas com {op}.", "Escolhe as duas laranjas e faz {op}.", "Acho que {op} resolve as laranjas."),
                listOf("Tu consegues!", "Boa sorte!", "Vais ver!", "Eu acredito em ti.", "Depois é contigo.", "Só mais um bocadinho.", "Ao teu ritmo.", "É só experimentar.", "Estou contigo.", "Piu!", "Já está meio feito.", "Isto é canja.", "A seguir é a tua vez.", "É um segredinho nosso.", "Mãos à obra!")
            ),
            Cat.Undo to Pack(
                listOf("Psst!", "Olha!", "Ideia!", "Já sei!", "Um truque!", "Piu!", "Espera lá!", "Boa!", "Uma dica!", "Segredo!", "Vê só!", "Experimenta!", "Pensa comigo.", "Um momento.", "Calma, que há solução."),
                listOf("Carrega em desfazer e tenta outro caminho.", "Um passinho atrás e o 24 volta a aparecer.", "O botão de desfazer é teu amigo.", "Desfazer é de graça e dá jeito.", "Volta um passo atrás e escolhe outros números.", "Há um caminho melhor logo ali atrás.", "Desfaz o último passo e vê o que acontece.", "Quem volta atrás encontra muitas vezes o caminho.", "Até a caturra volta atrás para ver melhor.", "Vale a pena recomeçar daqui.", "Este passo pode esperar. Desfaz!", "Mudar de ideia faz parte do jogo.", "Dá uma voltinha e experimenta outra conta."),
                listOf("Tu consegues!", "Eu ajudo.", "Ao teu ritmo.", "Vais ver!", "Piu!", "Estou contigo.", "É só voltar atrás.", "Desfazer também faz parte.", "Experimenta outra vez.", "Vai correr bem.", "Um bocadinho de paciência.", "Faz parte do jogo.", "Com calma.", "Com jeitinho!"),
            ),
            Cat.Think to Pack(
                listOf("Hmm...", "Piu...", "Deixa ver...", "Ora bem...", "Cá comigo...", "A pensar...", "Psst...", "Será...", "Hum...", "Já sei...", "Ora vejamos...", "Estou a ver...", "Um bocadinho...", "Cá estou eu...", "Pois...", "Humm...", "Quase..."),
                listOf("Será que uma soma ajuda?", "E se multiplicasse?", "Qual número escolho?", "Onde estará o 24?", "Se eu fosse o 24, onde me escondia?", "Acho que ouvi um número a espirrar.", "Será que vem aí uma divisão?", "Uma subtração pode ser boa ideia.", "Os números andam a esconder-se.", "Será que o 24 está atrás da cortina?", "Qual será a melhor conta?", "Estou a ver uma luzinha.", "Faço de conta que sou um número.", "O 24 vai aparecer!", "Acho que o 24 gosta de números pequenos.", "Um número grande dava jeito.", "Vou contar pelas penas.", "Tantas contas possíveis.", "Há tanto por onde escolher.", "Parece que vem aí uma ideia."),
                listOf("Hmm.", "Será?", "Vamos ver.", "Quase sei.", "Deixa-me pensar.", "Estou quase.", "Tantas ideias!", "Estou quase a saber.", "Já falta pouco.", "Boa pergunta.", "Já vem aí.", "Isto é um desafio giro.", "Que mistério!")
            ),
            Cat.TabStart to Pack(
                listOf("Tabuada!", "A tabuada chegou!", "Piu piu, tabuada!", "Aquece os dedinhos!", "Tabuada à vista!", "Cá estou eu!", "Olá, mundo das contas!", "Que bom, contas!", "Chegou a hora da tabuada!", "Contas fresquinhas!", "Asas prontas!", "Já cheguei!", "Toca a contar!", "Vamos a isto!", "Que giro, tabuada!", "Hoje há tabuada!", "Ao ataque!"),
                listOf("Vou ver as tuas contas.", "Os números estão em fila.", "Cada conta é um pulinho.", "Eu fico aqui no poleiro.", "A tabuada gosta de ti.", "Hoje há contas fresquinhas.", "Aqui joga-se ao teu ritmo, sem sementes.", "Aqui ganha quem joga.", "Isto é só para brincar com os números.", "Os números vêm em fila indiana.", "Respondo com palmas.", "Esta brincadeira dura o tempo que quiseres.", "Cada resposta certa é uma festa.", "Cada conta é um treino.", "Eu conto contigo.", "A tabuada é um jogo de memória.", "Vamos ver quem sabe mais, tu ou eu.", "Hoje apetece-me ver contas a voar.", "Quanto mais jogas, mais fácil fica.", "Estas contas já te conhecem."),
                listOf("Escolhe o resultado!", "Toca na resposta certa.", "Com todo o tempo do mundo.", "Eu espreito daqui.", "Piu!", "Depois conta-me!", "A resposta é toda tua.", "Quando quiseres.", "Eu faço de plateia.", "A primeira conta já vem aí.", "Começa quando quiseres!", "Boa sorte, piu!", "Pode ser pelos dedinhos.", "Toca a responder!", "Eu estou a torcer por ti.", "Vai ser divertido.", "Pensa com calma.", "Aqui vai a primeira!", "Preparar, apontar...")
            ),
            Cat.TabGood to Pack(
                listOf("Certo!", "Acertaste!", "Isso mesmo!", "Boa!", "Muito bem!", "Piu piu!", "Que tabuada!", "Perfeito!", "Conta feita!", "É isso!", "Que craque!", "Ora aí está!", "Em cheio!", "Bem apanhada!", "Era isso mesmo!", "Está certinho!", "Boa resposta!", "Isso é que é saber!", "Sim senhor!", "Bravo!", "Muito giro!", "Já está!", "Espetáculo!", "Que bom!", "Sabias!", "Acertaste à primeira!"),
                listOf("A tabuada sabe que és tu.", "Esse resultado estava à tua espera.", "Os números aplaudem.", "Nem precisaste dos dedos.", "Essa conta ficou arrumada.", "A tabuada ficou toda contente.", "Já a sabes de cor.", "Até a tabuada ficou a sorrir.", "Essa conta voou.", "Os números fizeram uma festa.", "Mais uma conta para a coleção.", "Já és craque nesta!", "Tens a tabuada na ponta da língua.", "Esta conta já é tua amiga.", "Foi rápido como um passarinho.", "A tabuada já é tua amiga.", "Os números dão-te os parabéns.", "Essa estava no papo.", "A tua cabeça é uma calculadora.", "Até o poleiro abanou.", "Esta conta já fazia parte do ninho.", "Que boa memória tens.", "Foi uma conta de mestre.", "Isso foi mesmo bem pensado.", "Tens jeito para a tabuada.", "Esse número estava mesmo no sítio.", "Acertaste logo, com confiança.", "Foi bonito de ver.", "Esse resultado já fala contigo."),
                listOf("Vem a próxima!", "Assim é que é!", "Estás a voar nas contas.", "Piu!", "Mais uma!", "Que bela conta.", "Continua a brilhar!", "Toca cá!", "Outra?", "A tabuada é contigo.", "Eu bato palmas com as asas.", "Que orgulho!", "Gosto de te ver assim.", "Aí vem mais uma.", "Isto está a correr lindamente.", "Continua a voar.", "Fico toda contente.", "Que boa maneira de brincar.", "Mais uma e voamos.", "Estou a adorar.")
            ),
            Cat.TabBad to Pack(
                listOf("Quase!", "Boa tentativa!", "Estás perto!", "Piu, piu!", "Vamos a mais uma!", "Foi por pouco!", "Bom esforço!", "Esta fica para a próxima!", "Quase, quase!", "Que bom tentar!", "Ora bem!", "Boa luta!", "Pertinho!", "Gostei da tentativa!", "Isso, tenta!", "Tantas contas, tanto treino!", "Já estás a aprender!", "Foi giro tentar!", "Que esforço bonito!"),
                listOf("A resposta estava pertinho.", "Cada conta que fazes é treino.", "A tabuada fica cada vez mais amiga.", "Conta devagarinho pelos dedos.", "Pensa numa fila de ovinhos.", "Guarda este resultado no ninho.", "Já sabes mais uma conta.", "Esta conta é esperta, mas tu também.", "Os números gostam de brincar.", "Treinar é assim: tentar, tentar e tentar.", "Daqui a pouco já a sabes de cor.", "A resposta já vem a caminho.", "Repara bem no número que sai.", "Com treino, tudo se aprende.", "Já ficas a conhecer esta conta.", "Aprender é uma aventura.", "Cada tentativa deixa-te mais esperto.", "Esta conta vai ficar tua amiga."),
                listOf("À próxima acertas.", "Tenta outra vez!", "Eu acredito em ti.", "Vamos a mais uma!", "Piu piu!", "Agora já sabes.", "A seguir é a tua vez.", "Respira e continua.", "Estou aqui contigo.", "Outra conta já!", "Vais ver que sai.", "À próxima é de vez.", "Guarda esta e segue.", "Eu fico a torcer.", "Vamos a outra.", "Tu consegues!", "Eu espero por ti.", "Segue em frente!"),
            ),
            Cat.TabStreak to Pack(
                listOf("Três seguidas!", "Que sequência!", "Estás imparável!", "Sempre a acertar!", "Que ritmo!", "Imparável!", "Que fila de acertos!", "Tabuada em festa!", "Estás em grande!", "Isto é uma série!", "Que festa!", "Estás imparável!", "Isto está a ser um espetáculo!"),
                listOf("Os números formam fila só para ti.", "Até a tabuada pede bis.", "Vais bem à frente.", "A minha crista está a dançar.", "Que coleção de acertos.", "Cada resposta é um degrau.", "Já tenho as asas cansadas de tanto aplaudir.", "Os teus dedos são muito espertos.", "Sabes a tabuada de cor e salteado.", "O poleiro até abana.", "Apanhas todas as contas!", "Isto é puro talento.", "Até as penas se arrepiam.", "Que cabeça tão rápida.", "Estou de bico aberto.", "Parece que a tabuada é tua amiga."),
                listOf("Mais uma!", "Continua assim!", "Piu!", "Quantas vais fazer?", "Quero ver até onde vais.", "Que orgulho!", "Dança comigo!", "Continua a voar.", "Bate essas asas!", "Que bela maratona.", "É de aplaudir!", "Eu acompanho!", "Só mais uma!", "Sempre em frente!", "Aposto que vem outra.", "Agora é que é!", "Já dei tantas palmas, estou contente!", "Faz-me mais uma festa!")
            ),
            Cat.TabThink to Pack(
                listOf("Hmm...", "Piu...", "Deixa ver...", "Ora bem...", "Cá comigo...", "A pensar...", "Psst...", "Será...", "Um, dois, três...", "Sete e oito...", "Estou a contar...", "Ora vejamos...", "Hum...", "Já sei...", "Quase...", "Calma...", "Piu, piu...", "Pois..."),
                listOf("Será que se conta pelos dedos?", "Se fossem ovos, quantos seriam?", "Uma fila de sementes ajudava.", "Os números andam escondidos.", "Acho que a resposta está perto.", "A tabuada é como uma escada.", "Cada tabuada tem um segredo.", "Vou contar de dois em dois.", "Pensa em pulinhos.", "Já tive esta conta no ninho.", "Uma pena a pensar vale por duas.", "Será par ou ímpar?", "A resposta deve acabar num número giro.", "Esta tabuada é comprida.", "Vou fechar os olhinhos e contar.", "Parece que sei esta.", "Pensa nos grupos de ovos.", "Os números estão a dançar.", "Já vai sair."),
                listOf("Ao teu ritmo.", "Eu espero.", "Hmm.", "Piu...", "Quase sei.", "Já vem aí.", "Tu consegues.", "Estou contigo.", "Que desafio giro!", "Boa!", "Que mistério!", "Vamos ver.", "Pensa com calma.", "Toca a escolher!", "Vai ser fácil, vais ver.", "Tem confiança.", "Estou a torcer.")
            ),
            Cat.TabChat to Pack(
                listOf("Sabias que as caturras assobiam melodias?", "Sabias que eu durmo com um pé no ar?", "O meu bico cresce a vida toda.", "Eu gosto muito de girassol.", "A minha crista mexe quando estou curiosa.", "Já tentei contar as minhas penas, mas são tantas!", "Se eu fosse uma conta, era uma soma.", "Dois mais dois? Quatro sementes.", "Eu sei contar até três: um, dois e muitos.", "Quando estou contente, bato com o bico.", "Já te disse que gosto de ti?", "Hoje o poleiro está especialmente confortável.", "Se eu tivesse dedos, contava neles.", "A tabuada do 10 é canja.", "A tabuada do 2 é só dobrar.", "A tabuada do 5 acaba sempre em 0 ou 5.", "O 9 tem um truque: os algarismos somam 9.", "Multiplicar é somar muitas vezes.", "Três ovos mais três ovos são seis ovos.", "Eu cá gosto de números redondos.", "Já alguma vez viste um ovo quadrado?", "Os pássaros aprendem muito, e eu aprendo contigo.", "Estou a aprender a tabuada contigo.", "Piu, que dia bom para contas!", "Eu canto e tu contas.", "Este jogo tem mais voltas do que o meu ninho.", "Ainda bem que estamos juntos.", "Já pensaste em ensinar a tabuada a um passarinho?"),
                listOf(),
                listOf()
            ),
            Cat.TabMilestone to Pack(
                listOf("Uau, que marco!", "Chegámos longe!", "Festa grande!", "Isto é histórico!", "Que grande série!", "Medalha de ouro!", "Mereces um aplauso enorme!", "Que maravilha!"),
                listOf("Já fizeste muitas contas certas.", "A tabuada já é tua amiga.", "Isto merece uma dança.", "O ninho todo está orgulhoso.", "Até as nuvens estão a aplaudir.", "Poucos chegam tão longe.", "Foi um grande treino.", "Hoje aprendeste muito."),
                listOf("Continua a brilhar!", "Que orgulho!", "Mais uma festa!", "Dança comigo!", "Vamos a mais!", "Estou toda contente!", "Isto é só o início!", "Guarda esta alegria!", "Podemos continuar?", "Piu!")
            ),
            Cat.Idea to Pack(
                listOf("Experimenta multiplicar dois números.", "O 24 gosta de 3 vezes 8.", "O 24 também é 4 vezes 6.", "E se fizesses 2 vezes 12?", "Procura dois números que deem 6 ou 8.", "Dois números iguais podem ajudar.", "Um número pequeno ajuda a multiplicar.", "Soma os dois números maiores e vê.", "Se houver um 1, multiplicar por ele não muda nada.", "Tenta tirar o número maior a outro.", "Dividir também se pode.", "Começa pelos números mais pequenos.", "O 12 e o 2 fazem 24.", "Faz primeiro uma conta fácil.", "Troca a ordem dos números.", "Procura dois números que se dão bem.", "Será que dois números fazem 8?", "Procura dois números que façam 12.", "Já tentaste somar tudo?", "Uma divisão pode dar um número pequeno.", "Olha para todos os números com calma.", "Podes desfazer e experimentar outra coisa.", "Para recomeçar, carrega no botão de recomeçar.", "O 24 também é 18 mais 6.", "O 24 também é 30 menos 6."),
                listOf(),
                listOf()
            ),
            Cat.TabHint to Pack(
                listOf("Dica: a tabuada do 5 acaba sempre em 0 ou 5.", "Dica: a tabuada do 10 é só juntar um zero.", "Dica: a tabuada do 2 é só dobrar.", "Dica: na tabuada do 9 os algarismos somam 9.", "Dica: 3 × 4 é o mesmo que 4 × 3.", "Dica: conta de dois em dois.", "Dica: conta de cinco em cinco.", "Dica: multiplicar é somar muitas vezes.", "Dica: 4 × 6 é 6 + 6 + 6 + 6.", "Dica: a tabuada do 4 é dobrar duas vezes.", "Dica: a tabuada do 6 é a do 3 a dobrar.", "Dica: a tabuada do 8 é a do 4 a dobrar.", "Dica: multiplicar por 1 não muda nada.", "Dica: multiplicar por 0 dá sempre 0.", "Dica: usa os dedos para contar.", "Dica: se sabes 5 × 6, sabes 6 × 5.", "Dica: para 7 × 8, faz 7 × 7 e soma 7.", "Dica: pensa em grupos de ovos."),
                listOf(),
                listOf()
            )
        )

        private val EN_BASE: Map<Cat, Pack> = mapOf(
            Cat.Start to Pack(
                listOf("Hello!", "Hi!", "Tweet tweet!", "There you are!", "So good to see you!", "I'm here!", "Wings ready!", "It's time!", "Here I am!", "Ready to play!", "What a lovely day to play!", "Well, hello!", "Just in time!", "Let's get to work!", "Let's play!", "Today will be good!", "Come on in!"),
                listOf("You have four numbers in front of you.", "Make 24 with all of them.", "The 24 is hiding around here.", "Each number is used only once.", "You can add, subtract, multiply and divide.", "There is always a way to 24.", "The numbers are in a good mood.", "I'll sit on my perch and watch.", "This one is a good one.", "Have you seen the numbers?", "Join two numbers at a time.", "Think calmly.", "There is more than one way to get there.", "Numbers love to play hide and seek.", "Every try is a discovery.", "Try any sums you like.", "Start with the number you like best.", "This 24 will be easy to find.", "The secret is to try."),
                listOf("I'll watch.", "At your own pace.", "You can do it.", "Have fun!", "Good luck!", "Count on me.", "I'm right here beside you.", "Whenever you like.", "Start wherever you want.", "Tweet!", "It will all go well.", "I'm cheering for you.", "Tell me how it went later.", "If you need it, there's a little help.", "Keep playing and you'll get there.", "Slowly does it.", "It will be fun.", "Time to think!", "Move the numbers as you like.", "The answer is all yours.")
            ),
            Cat.Good to Pack(
                listOf("Well done!", "Very good!", "That's it!", "Exactly!", "There it is!", "Bravo!", "How nice!", "I like it!", "Excellent!", "Spectacular!", "Brilliant!", "Perfect!", "How lovely!", "Hooray!", "Wow!", "Nice move!", "Great move!", "It's going well!", "Tweet tweet!", "Yay!", "Great idea!", "You have a knack!", "What talent!", "Oh, how good!", "Marvellous!", "Lovely!", "Spot on!", "Just like that!", "Nice one!", "Lovely job!"),
                listOf("You're on the right track.", "The 24 is closer.", "Closer and closer.", "That sum helps a lot.", "I like that result.", "Everything is fitting together.", "That will make 24.", "Good choice of numbers.", "You can see the 24 far away.", "You're thinking well.", "You have a good head.", "That number is very useful.", "The numbers agree with you.", "I spotted that one!", "You have an eye for numbers.", "You have a nose for this.", "Your mind is sharp.", "That move has style.", "It smells like 24.", "The 24 can hear your steps.", "The numbers are on your side.", "That's real thinking.", "Well caught.", "What a lovely thought.", "It's looking nice.", "Only a little left.", "You're doing this just right.", "Right on target.", "My feathers tingled.", "What a tidy sum."),
                listOf("Keep going!", "One more!", "Go ahead!", "Just like that!", "Don't stop now!", "Come on!", "Tweet!", "You can do it!", "I'm so happy!", "Almost there!", "Nearly there!", "Now it's up to you!", "Go for it!", "I'm clapping from here!", "Always climbing!", "You'll go even further!", "I want to see the rest!", "On to the next!", "I love watching you play!", "I'm enjoying this a lot!", "I'm so proud!", "Let's go!", "Just one more little step.", "Keep it up!")
            ),
            Cat.Curious to Pack(
                listOf("Hmm, interesting!", "Look at that!", "Let's see...", "Think with me.", "Nice try!", "Well, well!", "Wait a moment!", "How fun!", "Tweet?", "Let me see...", "I know!", "Good idea!", "I'm curious!", "Hmm...", "This is getting interesting!", "Ooh!", "Here we go!", "Aha!", "How interesting!", "Just look!"),
                listOf("Let's find another path.", "There is more than one way to 24.", "The 24 likes to be found.", "Try looking at the numbers another way.", "One small step back and it all gets clear.", "The numbers have a secret waiting for you.", "Every try shows a little more of the path.", "This can be solved another way too.", "The 24 has moved somewhere new.", "How about joining two other numbers?", "A nice path is waiting for you.", "Numbers love hide and seek.", "You found a new sum.", "Let's change our mind, just a little.", "A good idea is coming next.", "Try another order.", "Undo is a great friend.", "You have a good head for this.", "Every new sum shows a bit more of the path.", "Try swapping the numbers around."),
                listOf("I'll help.", "Undo is free!", "I'm with you.", "You can do it.", "It will be fun!", "At your own pace.", "Tweet!", "We'll get there.", "Go on!", "Try another sum!", "Exploring is fun!", "Count on me.", "Let's go!", "Think your own way.", "You'll see it work.", "Slowly does it.", "Good luck, tweet!", "Nice and easy.", "Let's go for it!", "I'm right here."),
            ),
            Cat.End to Pack(
                listOf("Almost there!", "So close!", "Nice try!", "You're right next to it!", "Great game!", "Shall we go again?", "Tweet, tweet!", "That was close!", "Good to see!", "Lovely attempt!", "Not far now!", "Good effort!", "You're learning!", "What an adventure!", "This is getting good!", "Let's go again!", "That was fun!", "What a good try!"),
                listOf("The 24 is right next door.", "One more go and the 24 appears.", "You found a path that almost gets there.", "Every try brings you closer.", "The numbers still keep a secret.", "You know one more path now.", "Your mind gets sharper every time.", "There is another path with the same numbers.", "The numbers love being shuffled again.", "The next one will be the one.", "The 24 is peeking out.", "Good ideas, these!", "You gave the numbers a good spin.", "You have the knack, just a little more.", "That is what learning is.", "Only a tiny bit left now.", "The numbers like you."),
                listOf("Tap restart.", "Let's go again!", "I'll help.", "You can do it!", "Third time lucky.", "The numbers are waiting.", "Restart calmly.", "Now is the time!", "Time to restart!", "Tweet!", "I'm right here with you.", "One more and done!", "Try another order.", "Another path, another adventure.", "You'll make it, I know.", "You're nearly there.", "One more spin!", "Try again."),
            ),
            Cat.Win to Pack(
                listOf("You did it!", "Congratulations!", "Hooray!", "Hurrah!", "How marvellous!", "Fantastic!", "Spectacular!", "Brilliant!", "Incredible!", "Sensational!", "Wow!", "You made 24!", "There it is!", "Bullseye!", "What a party!", "Beautiful!", "You won!", "Masterful!", "What a show!", "Applause for you!", "A great game!", "Well done, you!", "This deserves a party!"),
                listOf("The 24 is here!", "That 24 is all yours.", "You found the 24!", "What a good head!", "You solved this challenge.", "Congratulations to the numbers.", "You have a fantastic mind.", "The numbers threw a party.", "Even the seeds danced.", "I almost fell off my perch.", "I was left open-beaked.", "That was big thinking.", "This 24 was done very well.", "What a pretty sum.", "Even my feathers tingled.", "You're flying high now.", "This deserves a somersault.", "The neighbours will hear this.", "What a master move.", "I'm the happiest cockatiel in the world.", "It was wonderful to see.", "The 24 surrendered.", "I'll tell all the little birds.", "The whole nest is clapping.", "I'll do a dance."),
                listOf("One more?", "I'm proud!", "High wing!", "Another game now!", "Here comes another!", "What a happy day!", "Flap your wings!", "I'm so happy!", "I want more!", "Dance with me!", "You're flying!", "You're unstoppable!", "That's it!", "Applause!", "Keep this moment!", "I'm so proud of you!", "Let's celebrate!", "Today is a party day!")
            ),
            Cat.Help to Pack(
                listOf("Hint!", "Psst!", "Look!", "Tweet!", "A little help!", "Here you go!", "Take a look!", "Attention!", "A secret!", "Peek!", "Here's a clue!", "Listen!", "I have an idea!", "Clue!", "I know!", "Come here!", "Hey, listen!", "A little secret!"),
                listOf("Try {op} on the orange numbers.", "Use {op} on the orange numbers.", "Do {op} with the two orange ones.", "I bet on {op} for the orange ones.", "On the orange numbers, {op} is handy.", "With the orange ones, do {op}.", "Work on the orange ones with {op}.", "Join the orange ones with {op}.", "The first step is {op} on the orange ones.", "To start, {op} on the orange ones.", "Look at the orange ones and do {op}.", "The orange numbers like {op}.", "Give the orange ones a spin with {op}.", "Pick the two orange ones and do {op}.", "I think {op} solves the orange ones."),
                listOf("You can do it!", "Good luck!", "You'll see!", "I believe in you.", "After that it's up to you.", "Just a little more.", "At your own pace.", "Just try it.", "I'm with you.", "Tweet!", "It's half done.", "It's a piece of cake.", "Next is your turn.", "Don't tell anyone.", "Let's get to work!")
            ),
            Cat.Undo to Pack(
                listOf("Psst!", "Look!", "Idea!", "I know!", "A trick!", "Tweet!", "Wait a moment!", "Nice!", "A tip!", "A secret!", "Have a look!", "Try this!", "Think with me.", "One moment.", "Easy, there is a way."),
                listOf("Tap undo and try another path.", "One small step back and the 24 shows up again.", "The undo button is your friend.", "Undo is free and very handy.", "Go one step back and pick other numbers.", "There is a better path just behind you.", "Undo the last step and see what happens.", "Whoever steps back often finds the way.", "Even the cockatiel steps back to see better.", "It is worth restarting from here.", "This step can wait. Undo!", "Changing your mind is part of the game.", "Take a little turn and try another sum."),
                listOf("You can do it!", "I'll help.", "At your own pace.", "You'll see!", "Tweet!", "I'm with you.", "Just step back.", "It is all part of the game.", "Try again.", "Go for it.", "It will go well.", "A little patience.", "Nice and easy.", "With a little care!"),
            ),
            Cat.Think to Pack(
                listOf("Hmm...", "Tweet...", "Let me see...", "Now then...", "Thinking...", "Psst...", "Could it be...", "Um...", "I know...", "Let's see...", "I can see it...", "A thousand ideas...", "A moment...", "Here I am...", "Well...", "Hmmm...", "Almost..."),
                listOf("Will a sum help?", "What if I multiplied?", "Which number do I pick?", "Where is the 24?", "If I were the 24, where would I hide?", "I think I heard a number sneeze.", "Is a division coming?", "A subtraction could be a good idea.", "The numbers are hiding.", "Is the 24 behind the curtain?", "Which sum is best?", "I can see a little light.", "I'll pretend to be a number.", "The 24 will show up!", "I think the 24 likes small numbers.", "A big number would be handy.", "I'll count with my feathers.", "So many possible sums.", "So much to choose from.", "It looks like an idea is coming."),
                listOf("Hmm.", "Could it be?", "Let's see.", "I almost know.", "Let me think.", "Nearly there.", "So many ideas!", "I don't know yet.", "Almost there.", "Good question.", "It's coming.", "This is a fun challenge.", "What a mystery!")
            ),
            Cat.TabStart to Pack(
                listOf("Times tables!", "Times tables are here!", "Tweet tweet, times tables!", "Warm up your fingers!", "Times tables ahead!", "Here I am!", "Hello, world of sums!", "Yay, sums!", "Time for times tables!", "Fresh sums!", "Wings ready!", "I'm here!", "Time to count!", "Let's go!", "How fun, times tables!", "Times tables today!", "Attack!"),
                listOf("I'll watch your sums.", "The numbers are in line.", "Every sum is a little hop.", "I'll stay here on my perch.", "The times tables like you.", "There are fresh sums today.", "Here you play at your own pace, no seeds.", "Everyone who plays wins here.", "This is just for playing with numbers.", "The numbers come in single file.", "I answer with claps.", "This game lasts as long as you like.", "Every right answer is a party.", "Every sum is practice.", "I'm counting on you.", "Times tables are a memory game.", "Let's see who knows more, you or me.", "Today I feel like seeing sums fly.", "The more you play, the easier it gets.", "These sums already know you."),
                listOf("Pick the result!", "Tap the right answer.", "All the time in the world.", "I'll peek from here.", "Tweet!", "Tell me later!", "The answer is all yours.", "Whenever you like.", "I'll be the audience.", "The first sum is coming.", "Start whenever you want!", "Good luck, tweet!", "You can use your fingers.", "Time to answer!", "I'm cheering for you.", "It will be fun.", "Think calmly.", "Here comes the first!", "Playing, you learn.", "Ready, steady...")
            ),
            Cat.TabGood to Pack(
                listOf("Right!", "You got it!", "Exactly!", "Good!", "Well done!", "Tweet tweet!", "What a sum!", "Perfect!", "Sum done!", "That's it!", "What a star!", "There it is!", "Bullseye!", "Well caught!", "That was it!", "Spot on!", "Good answer!", "That's knowing it!", "Well done, you!", "Bravo!", "Lovely!", "Done!", "Spectacular!", "How nice!", "You knew it!", "Right the first time!", "So good!"),
                listOf("The times table knows it's you.", "That result was waiting for you.", "The numbers clap.", "You didn't even need your fingers.", "That sum is all tidy.", "The times table is so happy.", "You know it by heart.", "Even the times table smiled.", "That sum flew.", "The numbers threw a party.", "One more sum for the collection.", "You're a pro at this one!", "You have the times table on the tip of your tongue.", "This sum is your friend now.", "As quick as a little bird.", "Even times tables don't scare you now.", "The numbers congratulate you.", "That was in the bag.", "Your head is a calculator.", "This sum already belonged in the nest.", "What a good memory.", "That was a master sum.", "That was really well thought.", "You have a knack for times tables.", "That number was right in place.", "You got it without a doubt.", "It was lovely to see.", "That result already talks to you."),
                listOf("Here comes the next!", "That's how!", "You're flying through sums.", "Tweet!", "One more!", "What a nice sum.", "Keep shining!", "High wing!", "Another?", "The times tables are yours.", "I clap with my wings.", "So proud!", "I love seeing you like this.", "Here comes another.", "This is going beautifully.", "Don't stop now.", "I'm so happy.", "What a good way to play.", "One more and we fly.", "I'm loving it.", "What a great job.", "This is so much fun.")
            ),
            Cat.TabBad to Pack(
                listOf("Almost!", "Nice try!", "You're close!", "Tweet, tweet!", "Let's do another!", "That was close!", "Good effort!", "This one is for next time!", "So close!", "Great to try!", "Well now!", "Good fight!", "Nearly!", "I liked that try!", "Go on, try!", "So many sums, so much practice!", "You're already learning!", "It was fun to try!", "What a lovely effort!"),
                listOf("The answer was right there.", "Every sum you do is practice.", "The times table gets friendlier every time.", "Count slowly on your fingers.", "Think of a row of little eggs.", "Keep this result in the nest.", "You know one more sum now.", "This sum is clever, but so are you.", "Numbers love to play.", "Practice is like that: try, try and try.", "Soon you will know it by heart.", "The answer is on its way.", "Look closely at the number that comes out.", "With practice, anything can be learned.", "Now you know this sum.", "Learning is an adventure.", "Every try makes you sharper.", "This sum will become your friend."),
                listOf("Next time you'll get it.", "Try again!", "I believe in you.", "Let's do another!", "Tweet tweet!", "Now you know.", "Next one is yours.", "Breathe and carry on.", "I'm here with you.", "Another sum now!", "You'll see it work.", "Next time is the time.", "Keep this one and go.", "I'm cheering for you.", "Let's do one more.", "You can do it!", "I'll wait for you.", "Keep going!"),
            ),
            Cat.TabStreak to Pack(
                listOf("Three in a row!", "What a streak!", "You can't stop!", "Always right!", "What a rhythm!", "Wow!", "Unstoppable!", "What a row of hits!", "Times tables party!", "You're on fire!", "This is a series!", "What a party!", "You're unstoppable!", "What a show!"),
                listOf("The numbers line up just for you.", "Even the times tables ask for an encore.", "You're way out in front.", "My crest is dancing.", "What a collection of hits.", "Every answer is a step.", "I'm out of claps to give.", "Your fingers are very clever.", "You know your times tables inside out.", "Even the perch shakes.", "You catch every sum!", "This isn't luck, it's knowing.", "Even my feathers tingle.", "What a quick mind.", "My beak is open wide.", "It seems the times tables are your friend."),
                listOf("One more!", "Keep it up!", "Tweet!", "How many will you do?", "I want to see how far you go.", "So proud!", "Dance with me!", "Don't stop now.", "Flap those wings!", "What a marathon.", "Applause!", "I'm with you!", "Just one more!", "You're on a roll!", "Always forward!", "I bet another is coming.", "Now is the time!", "I'm losing count of the claps.", "Give me another party!")
            ),
            Cat.TabThink to Pack(
                listOf("Hmm...", "Tweet...", "Let me see...", "Now then...", "Thinking...", "Psst...", "Could it be...", "One, two, three...", "Seven and eight...", "I'm counting...", "Let's see...", "Um...", "I know...", "Almost...", "Easy...", "Well..."),
                listOf("Could we count on fingers?", "If they were eggs, how many?", "A row of seeds would help.", "The numbers are hiding.", "I think the answer is near.", "A times table is like a ladder.", "Every times table has a secret.", "I'll count in twos.", "Think in little hops.", "I had this sum in the nest once.", "A feather that thinks is worth two.", "Is it even or odd?", "The answer should end in a fun number.", "This times table is long.", "I'll close my little eyes and count.", "I think I know this one.", "Think of groups of eggs.", "The numbers are dancing.", "It's coming out."),
                listOf("At your own pace.", "I'll wait.", "Hmm.", "Tweet...", "I almost know.", "It's coming.", "You can do it.", "I'm with you.", "What a fun challenge!", "Good!", "What a mystery!", "Let's see.", "Think calmly.", "Time to choose!", "It will be easy, you'll see.", "Trust yourself.", "I'm cheering.")
            ),
            Cat.TabChat to Pack(
                listOf("Did you know cockatiels whistle tunes?", "Did you know I sleep with one foot in the air?", "My beak grows all my life.", "I really like sunflower seeds.", "My crest moves when I'm curious.", "I tried to count my feathers, but there are so many!", "If I were a sum, I'd be an addition.", "Two plus two? Four seeds.", "I can count to three: one, two and many.", "When I'm happy, I tap my beak.", "Did I tell you I like you?", "Today the perch is extra comfortable.", "If I had fingers, I'd count on them.", "The ten times table is a piece of cake.", "The two times table is just doubling.", "The five times table always ends in 0 or 5.", "The nine has a trick: its digits add up to 9.", "Multiplying is adding many times.", "Three eggs plus three eggs is six eggs.", "I like round numbers.", "Have you ever seen a square egg?", "Birds don't go to school, but I learn with you.", "I'm learning times tables with you.", "Tweet, what a good day for sums!", "I sing and you count.", "This game has more twists than my nest.", "I'm glad we're together.", "Have you thought about teaching times tables to a little bird?"),
                listOf(),
                listOf()
            ),
            Cat.TabMilestone to Pack(
                listOf("We've come far!", "Big party!", "Congratulations!", "This is historic!", "What a great streak!", "Gold medal!", "You deserve a huge applause!", "How marvellous!"),
                listOf("You've done many right sums.", "Times tables are your friend now.", "This deserves a dance.", "The whole nest is proud.", "Even the clouds are clapping.", "Few get this far.", "That was great practice.", "You learned a lot today."),
                listOf("Keep shining!", "So proud!", "Another party!", "Dance with me!", "Let's go for more!", "I'm so happy!", "This is just the start!", "Keep this joy!", "Can we go on?", "Tweet!")
            ),
            Cat.Idea to Pack(
                listOf("Try multiplying two numbers.", "The 24 likes 3 times 8.", "The 24 is also 4 times 6.", "What if you did 2 times 12?", "Look for two numbers that make 6 or 8.", "Two equal numbers can help.", "A small number is good for multiplying.", "Add the two biggest numbers and see.", "If there is a 1, multiplying by it changes nothing.", "Try taking the biggest number from another.", "Dividing is allowed too.", "Start with the smallest numbers.", "The 12 and the 2 make 24.", "Do an easy sum first.", "Swap the order of the numbers.", "Look for two numbers that get along.", "Could two numbers make 8?", "Look for two numbers that make 12.", "Have you tried adding everything?", "A division can give a small number.", "Look at all the numbers calmly.", "You can undo if you don't like it.", "To start again, press restart.", "The 24 is also 18 plus 6.", "The 24 is also 30 minus 6."),
                listOf(),
                listOf()
            ),
            Cat.TabHint to Pack(
                listOf("Hint: the 5 times table always ends in 0 or 5.", "Hint: the 10 times table is just adding a zero.", "Hint: the 2 times table is just doubling.", "Hint: in the 9 times table the digits add up to 9.", "Hint: 3 × 4 is the same as 4 × 3.", "Hint: count in twos.", "Hint: count in fives.", "Hint: multiplying is adding many times.", "Hint: 4 × 6 is 6 + 6 + 6 + 6.", "Hint: the 4 times table is doubling twice.", "Hint: the 6 times table is the 3 times table doubled.", "Hint: the 8 times table is the 4 times table doubled.", "Hint: multiplying by 1 changes nothing.", "Hint: multiplying by 0 is always 0.", "Hint: use your fingers to count.", "Hint: if you know 5 × 6, you know 6 × 5.", "Hint: if you don't know 7 × 8, do 7 × 7 and add 7.", "Hint: think of groups of eggs."),
                listOf(),
                listOf()
            )
        )

        /** Adds the extra parts of [more] after the parts of [base] in every category (a category that only [more] has is added whole). */
        private fun join(base: Map<Cat, Pack>, vararg more: Map<Cat, Pack>): Map<Cat, Pack> {
            val all = base.toMutableMap()
            for (m in more) for ((c, x) in m) {
                val p = all[c]
                all[c] = if (p == null) x else Pack(p.openers + x.openers, p.middles + x.middles, p.closers + x.closers)
            }
            return all
        }

        /** Reads the phrases of a language that is not built in ("es", ...). The app sets it; the answer is kept. */
        @Volatile var loader: ((String) -> Map<Cat, Pack>?)? = null
        private val loaded = java.util.concurrent.ConcurrentHashMap<String, Map<Cat, Pack>>()
        private fun extra(lang: String): Map<Cat, Pack>? = loaded[lang] ?: loader?.invoke(lang)?.also { loaded[lang] = it }
        val PT: Map<Cat, Pack> = join(PT_BASE, PhrasesMore.PT, PhrasesMore2.PT, PhrasesMore3.PT, PhrasesMore4.PT, PhrasesMore5.PT, PhrasesMore6.PT)
        val EN: Map<Cat, Pack> = join(EN_BASE, PhrasesMore.EN, PhrasesMore2.EN, PhrasesMore3.EN, PhrasesMore4.EN, PhrasesMore5.EN, PhrasesMore6.EN)
    }
}
