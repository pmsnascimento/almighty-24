// More messages (round 5): every category brought to the same size. Added after the lists in Phrases.kt, PhrasesMore.kt, PhrasesMore2.kt and PhrasesMore3.kt and PhrasesMore4.kt.
package app.almighty.game24.engine

/** Extra parts for each category and language. The same texts are in levels/packs/base.json. */
internal object PhrasesMore5 {
    val PT: Map<Cat, Pack> = mapOf(
        Cat.Start to Pack(listOf("Bom dia, jogador!"), listOf("Os números já fizeram o aquecimento.", "O 24 está a fazer-se de difícil, como sempre."), listOf("Eu vigio o ninho.", "Não te esqueças de te divertir.")),
        Cat.Curious to Pack(listOf("Que surpresa!"), listOf("Este caminho tem curvas.", "Parece que o 24 mudou de casa."), listOf("Pensa noutro caminho.")),
        Cat.End to Pack(listOf("Que luta!", "Que jogo giro!", "Uf, que corrida!"), listOf("Foi um jogo cheio de voltas.", "Fizeste os números suar.", "O 24 teve de se esforçar para escapar.", "Cada jogo é um bocadinho de aprendizagem."), listOf("Esta noite sonho com o 24.", "Anda, que há mais números!")),
        Cat.Win to Pack(listOf("Hip, hip, hurra!", "Que jogada de mestre!"), listOf("O 24 rendeu-se sem lutar.", "Os números fizeram uma roda de alegria."), listOf("Quero uma foto contigo!", "Esta merece um piu bem alto!")),
        Cat.Help to Pack(listOf("Cá vai a ajuda!", "Segredo da caturra!", "Psiu, psiu!"), listOf("Faz uma tentativa com {op} nas laranjas.", "Dá uma hipótese a {op} nos números laranja.", "Creio que {op} resulta nas laranjas."), listOf("Custa uma semente, mas vale.", "Se não resultar, desfaz.", "Eu acho que sim!")),
        Cat.Undo to Pack(listOf("Opa, calma!"), listOf("O desfazer é o melhor amigo das contas."), listOf("Experimenta já!")),
        Cat.Think to Pack(listOf("Que coisa..."), listOf("Tanto número e eu aqui sem calculadora.", "Se o 24 estiver aqui, ele esconde-se bem.", "Acho que o 24 anda a dar uma volta."), listOf("Isto é um quebra-cabeças.", "Deixa-me pensar mais um segundo.", "Calma, calma.")),
        Cat.TabStart to Pack(listOf("Vamos treinar o cérebro!", "Aqui vamos nós outra vez!"), listOf("Os números estão a aquecer as asas.", "Eu fico de olho nas respostas.", "Hoje vais ver que as contas são fáceis.", "A tabuada trouxe um sorriso."), listOf("Respira e escolhe.", "Começa pela que quiseres.", "Eu estarei aqui.")),
        Cat.TabGood to Pack(listOf("Que certeiro!"), listOf("Os números ficaram em fila indiana.", "Acertar é a tua especialidade."), listOf("Isso é que é calcular!", "Assim se aprende!")),
        Cat.TabBad to Pack(listOf("Hum, quase quase!"), listOf("A resposta estava no cantinho ao lado."), listOf("Cada tentativa é um passo.")),
        Cat.TabStreak to Pack(listOf("Que fogo!", "Está a rolar!"), listOf("Estás a pôr as contas no bolso.", "A tabuada já nem pestaneja.", "Os números estão a ficar tontos de tantos acertos.", "Parece que sabes a tabuada de cor e salteado."), listOf("Deixa-me bater palmas!", "Não há quem te trave!", "Bravo, bravo!")),
        Cat.TabThink to Pack(listOf("Hum, deixa ver...", "Eis a questão..."), listOf("Se eu juntar os dedinhos, já chego lá.", "Uma conta de cada vez, devagarinho.", "Esta tabuada tem muito que se lhe diga.", "Estou a ouvir a resposta ao longe."), listOf("Vem aí a resposta.", "Ainda estou a contar.", "Eu também gosto de pensar.")),
        Cat.TabMilestone to Pack(listOf("Que dia histórico!", "Foguetes e confettis!", "Uma salva de palmas!"), listOf("O ninho vai pôr uma placa em tua honra.", "Conseguiste uma série de campeão.", "Os números já têm o teu autógrafo.", "Esta série está pronta para a vitrine."), listOf("Quero uma dança contigo!", "Que mais vais fazer?", "Isto vai dar história!", "Pia comigo, pia!")),
        Cat.Nudge to Pack(listOf("Hum, olha!"), listOf("O {n} faz-me lembrar uma ideia.", "O {n} anda com ar misterioso.", "O {n} está com vontade de entrar em ação."), listOf("Só a pensar...", "Deixo-te a pensar nisto.", "Como achares melhor.")),
        Cat.Again to Pack(listOf("Ora, outra vez!", "Tudo fresquinho!", "Aqui vamos nós!"), listOf("Os números voltaram felizes.", "Agora é uma folha em branco.", "O 24 está a rir-se baixinho.", "Nova mesa, nova esperança."), listOf("Nós conseguimos!", "Eu aposto em ti.", "Mais uma, se faz favor!")),
    )

    val EN: Map<Cat, Pack> = mapOf(
        Cat.Start to Pack(listOf("Hello there!", "Good day, player!"), listOf("The numbers have already warmed up.", "24 is playing hard to get, as always."), listOf("I'll guard the nest.", "Don't forget to have fun.")),
        Cat.Curious to Pack(listOf("What a surprise!"), listOf("This path has curves.", "It seems 24 moved house."), listOf("Think of another path.")),
        Cat.End to Pack(listOf("What a fight!", "What a fun game!", "Phew, what a run!"), listOf("It was a game full of twists.", "You made the numbers sweat.", "24 had to try hard to escape.", "Every game is a little bit of learning."), listOf("Tonight I'll dream of 24.", "Come on, there are more numbers!")),
        Cat.Win to Pack(listOf("Hip, hip, hooray!", "What a lovely move!"), listOf("24 surrendered without a fight.", "The numbers formed a circle of joy."), listOf("I want a photo with you!", "This one deserves a loud tweet!")),
        Cat.Help to Pack(listOf("Here comes help!", "Cockatiel secret!", "Psst, psst!"), listOf("Give it a try with {op} on the orange ones.", "Give {op} a chance on the orange numbers.", "I believe {op} works on the orange ones."), listOf("It costs a seed, but it's worth it.", "If it doesn't work, undo.", "I think so!")),
        Cat.Undo to Pack(listOf("Whoa, easy!"), listOf("Undo is sums' best friend."), listOf("Try it now!")),
        Cat.Think to Pack(listOf("What a thing..."), listOf("So many numbers and me without a calculator.", "If 24 is here, it hides well.", "I think 24 is out for a walk."), listOf("This is a brain teaser.", "Let me think one more second.", "Easy, easy.")),
        Cat.TabStart to Pack(listOf("Let's train the brain!", "Here we go again!"), listOf("The numbers are warming up their wings.", "I'll keep an eye on the answers.", "Today you'll see sums are easy.", "The times table brought a smile."), listOf("Breathe and choose.", "Start with whichever you like.", "I'll be right here.")),
        Cat.TabGood to Pack(listOf("So accurate!"), listOf("The numbers lined up in single file.", "Getting it right is your speciality."), listOf("That's calculating!", "That's how you learn!")),
        Cat.TabBad to Pack(listOf("Hm, almost almost!"), listOf("The answer was in the corner next to it."), listOf("Every attempt is a step.")),
        Cat.TabStreak to Pack(listOf("What fire!", "It's rolling!"), listOf("You're putting the sums in your pocket.", "The times table doesn't even blink.", "The numbers are dizzy from so many hits.", "You seem to know the times table by heart."), listOf("Let me clap!", "Bravo, bravo!")),
        Cat.TabThink to Pack(listOf("Hm, let me see...", "Here's the question..."), listOf("If I put my little fingers together, I'll get there.", "One sum at a time, slowly.", "This times table has a lot to say.", "I can hear the answer in the distance."), listOf("I'm still counting.", "I like thinking too.")),
        Cat.TabMilestone to Pack(listOf("What a historic day!", "Fireworks and confetti!"), listOf("The nest will put up a plaque in your honour.", "You got a champion's streak.", "The numbers already have your autograph.", "This streak is ready for the showcase."), listOf("I want a dance with you!", "What will you do next?", "This will make history!", "Tweet with me, tweet!")),
        Cat.Nudge to Pack(listOf("Hm, look!"), listOf("The {n} reminds me of an idea.", "The {n} looks mysterious.", "The {n} wants to get into action."), listOf("Just thinking...", "I'll leave you to think about it.", "As you see fit.")),
        Cat.Again to Pack(listOf("Well, again!", "All fresh!", "Here we go!"), listOf("The numbers came back happy.", "Now it's a blank page.", "24 is laughing quietly.", "New table, new hope."), listOf("We can do it!", "I'm betting on you.", "One more, please!")),
    )
}
