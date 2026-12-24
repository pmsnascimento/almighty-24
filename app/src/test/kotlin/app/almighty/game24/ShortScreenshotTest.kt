package app.almighty.game24

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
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

/** A short window (a small tablet in portrait, a split screen): the cockatiel must never sit on top of the buttons at the top. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "pt-w411dp-h560dp-mdpi", sdk = [34])
class ShortScreenshotTest {
    @get:Rule val rule = createComposeRule()

    @Test fun home() {
        val p = Progress(ApplicationProvider.getApplicationContext<android.content.Context>().filesDir).also { it.reset() }
        rule.setContent {
            CompositionLocalProvider(LocalColors provides LightColors, LocalTexts provides Texts("pt"), LocalVersion provides "1.0.15") {
                Box(Modifier.fillMaxSize().background(LightColors.bg)) { Adaptive(false) { HomeScreen(p, null, {}) {} } }
            }
        }
        rule.onRoot().captureRoboImage("build/shots/short-home.png")
    }
}
