package app.almighty.game24

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.captureRoboImage
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/**
 * Android 16 ignores the portrait lock on large screens, so the game can open in landscape on a tablet.
 * These screenshots (a 1280 x 800 dp landscape window) show that every main screen still fits and stays readable.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "pt-w1280dp-h800dp-mdpi", sdk = [34])
class TabletScreenshotTest {
    @get:Rule val rule = createComposeRule()

    private fun progress() = Progress(ApplicationProvider.getApplicationContext<android.content.Context>().filesDir).also { it.reset() }
    private fun shot(name: String) = rule.onRoot().captureRoboImage("build/shots/tablet-$name.png")

    @Composable
    private fun Frame(content: @Composable () -> Unit) {
        CompositionLocalProvider(LocalColors provides LightColors, LocalTexts provides Texts("pt"), LocalVersion provides "1.0.4") {
            Box(Modifier.fillMaxSize().background(LightColors.bg)) { ContentWidth { content() } }
        }
    }

    @Test fun home() { val p = progress(); rule.setContent { Frame { HomeScreen(p, null, {}) {} } }; shot("home") }

    @Test fun play() {
        val p = progress()
        rule.setContent { Frame { PlayScreen(p, Screen.Play(1, 1, 100001L), {}, {}) } }
        rule.waitForIdle(); Thread.sleep(1500); rule.waitForIdle()
        shot("play")
    }

    @Test fun worlds() { val p = progress(); rule.setContent { Frame { WorldsScreen(p, {}, {}) } }; shot("worlds") }
}
