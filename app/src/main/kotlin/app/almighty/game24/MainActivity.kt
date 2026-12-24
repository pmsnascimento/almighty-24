// Android entry point. The game itself is in the shared sources.
package app.almighty.game24

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.ui.graphics.toArgb

/** Thin Android shell. The game itself is in the shared sources (App.kt). */
class MainActivity : ComponentActivity() {
    /** Starts the game: loads the saved progress and shows the shared [App] screen. */
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Sounds.init(this)
        val progress = Progress(filesDir)
        setContent {
            App(
                progress, BuildConfig.VERSION_NAME, isSystemInDarkTheme(), updates = BuildConfig.UPDATES,
                onColors = { colors ->
                    val bar = colors.bg.toArgb()
                    val style = if (colors.dark) SystemBarStyle.dark(bar) else SystemBarStyle.light(bar, bar)
                    enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
                },
                openUrl = { url ->
                    if (url.startsWith("https://github.com/")) runCatching { startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(url))) }
                },
                backHandler = { enabled, onBack -> BackHandler(enabled, onBack) },
                content = { modifier, body -> Box(modifier.systemBarsPadding()) { body() } },
            )
        }
    }

    // She is silent when the app is not on screen.
    override fun onPause() { Sounds.away(true); super.onPause() }
    // Sounds are allowed again.
    override fun onResume() { super.onResume(); Sounds.away(false) }
}
