// The root of the game: chooses the screen to show and gives colours and texts to all screens.
package app.almighty.game24

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.*
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.Modifier
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Every screen of the game. The app shows exactly one at a time. */
sealed interface Screen {
    /** The start screen. */
    data object Home : Screen
    /** The list of all eggs. */
    data object Worlds : Screen
    /** The parents menu, behind a small multiplication gate. */
    data object Parents : Screen
    /** The cockatiels the player has won. */
    data object Collection : Screen
    /** The accessories of each cockatiel. */
    data object Wardrobe : Screen
    /** Theme, language, updates and about. */
    data object Settings : Screen
    /** The times-table practice. */
    data object Tabuada : Screen
    /** The games inside one egg. */
    data class Egg(val tier: Int, val egg: Int) : Screen
    /** One puzzle. [level] 0 is a free game; [seed] makes the puzzle the same every time. */
    data class Play(val tier: Int, val level: Int, val seed: Long) : Screen
}

/**
 * The whole game, shared by the Android and the Windows app. The platform gives it the saved
 * progress, the system theme and language, and a back-button hook.
 */
@Composable
fun App(
    progress: Progress,
    version: String,
    systemDark: Boolean,
    modifier: Modifier = Modifier,
    onColors: (Colors) -> Unit = {},
    openUrl: (String) -> Unit = {},
    backHandler: @Composable (enabled: Boolean, onBack: () -> Unit) -> Unit = { _, _ -> },
    updates: Boolean = true,
    content: @Composable (Modifier, @Composable () -> Unit) -> Unit = { m, body -> Box(m) { body() } },
) {
    // App state: the current screen and the saved choices that change the look.
    var screen by remember { mutableStateOf<Screen>(Screen.Home) }
    // Counts how many times the same game was started again (Repeat), so the game screen starts fresh.
    var round by remember { mutableIntStateOf(0) }
    var rev by remember { mutableIntStateOf(0) }
    var theme by remember { mutableIntStateOf(progress.theme) }
    var lang by remember { mutableIntStateOf(progress.language) }
    var skinId by remember { mutableStateOf(progress.selectedSkin) }
    var leftHanded by remember { mutableStateOf(progress.leftHanded) }
    var uiSize by remember { mutableIntStateOf(progress.uiSize) }
    val colors = when (theme) { 1 -> LightColors; 2 -> DarkColors; 3 -> AmoledColors; else -> if (systemDark) DarkColors else LightColors }
    val texts = remember(lang) { Texts(Strings.language(lang)) }
    Accessories.flagLang = texts.lang
    SideEffect { onColors(colors); Sounds.muted = progress.muted; Sounds.haptics = progress.haptics }
    var update by remember { mutableStateOf<app.almighty.game24.engine.Updates.Info?>(null) }
    // Once at start: check for a new version, at most once a day.
    LaunchedEffect(Unit) {
        val due = System.currentTimeMillis() - progress.lastCheck > app.almighty.game24.engine.Updates.EVERY_HOURS * 3_600_000L
        if (updates && progress.autoUpdate && due) {
            update = withContext(Dispatchers.IO) { runCatching { Updater.check(version) }.getOrNull() }
            progress.checked(System.currentTimeMillis())
        }
    }
    backHandler(screen != Screen.Home) {
        screen = backOf(screen)
    }
    // Give colours, skin, texts and version to every screen, then show the current one.
    CompositionLocalProvider(LocalColors provides colors, LocalSkin provides Skins.byId(skinId), LocalTexts provides texts, LocalVersion provides version, LocalUpdates provides updates) {
        content(modifier.fillMaxSize().background(colors.bg).pointerInput(Unit) {
            awaitPointerEventScope { while (true) { awaitPointerEvent(androidx.compose.ui.input.pointer.PointerEventPass.Initial); Sounds.touched() } }
        }) {
            UiScale(uiSize) { Adaptive(leftHanded) { key(rev) {
                when (val s = screen) {
                    Screen.Home -> HomeScreen(progress, update, onUpdate = { u -> openUrl(u.url) }, onGo = { screen = it })
                    Screen.Settings -> SettingsScreen(progress, version, openUrl, onBack = { screen = Screen.Home }, onTheme = { theme = it }, onLanguage = { progress.setLanguage(it); lang = it }, onHand = { progress.setLeftHanded(it); leftHanded = it }, onSize = { progress.setUiSize(it); uiSize = it })
                    Screen.Tabuada -> TabuadaScreen(progress, onBack = { screen = Screen.Home })
                    Screen.Collection -> CollectionScreen(progress, onBack = { screen = Screen.Home }, onPick = { skinId = it }, onWardrobe = { screen = Screen.Wardrobe })
                    Screen.Wardrobe -> WardrobeScreen(progress, onBack = { screen = Screen.Home })
                    Screen.Worlds -> WorldsScreen(progress, onGo = { screen = it }, onBack = { screen = Screen.Home })
                    is Screen.Egg -> EggScreen(progress, s, onGo = { screen = it }, onBack = { screen = Screen.Worlds }, onSkin = { skinId = it })
                    Screen.Parents -> ParentsScreen(progress, onBack = { screen = Screen.Home }, onReset = { skinId = progress.selectedSkin; rev++ })
                    is Screen.Play -> key(round) { PlayScreen(progress, s, onGo = { if (it == screen) round++; screen = it }, onSkin = { skinId = it }, onExit = { screen = backOf(s) }) }
                }
            } } }
            ToastHost()
        }
    }
}

/** Where the back button leads: a game returns to its egg, an egg to the worlds, the rest to the home screen. */
fun backOf(s: Screen): Screen = when {
    s is Screen.Play && s.level > 0 -> Screen.Egg(s.tier, Worlds.of(s.tier).eggOf(s.level))
    s is Screen.Egg -> Screen.Worlds
    else -> Screen.Home
}
