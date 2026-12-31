package local.dibs.ui.look

import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import local.dibs.data.shapes.Status

/** The same colours as the window on the PC. */
object Ink {
    val bg = Color(0xFF090A0C)
    val panel = Color(0xFF0F1013)
    val tile = Color(0xFF16181C)
    val lifted = Color(0xFF1E2026)

    /** One you picked. */
    val picked = Color(0xFF1C2638)
    val field = Color(0xFF131418)
    val line = Color(0xFF262930)
    val text = Color(0xFFE5E7EC)
    val faint = Color(0xFF888D99)
    val blue = Color(0xFF70AAFF)
    val violet = Color(0xFFA78BFA)
    val green = Color(0xFF4AD093)
    val amber = Color(0xFFFAB84C)
    val red = Color(0xFFFA7174)
    val onColor = Color(0xFF090A0C)
}

fun columnColor(status: String) = when (status) {
    Status.DOING -> Ink.blue
    Status.NEEDS_YOU -> Ink.amber
    Status.DONE -> Ink.green
    Status.IDEA -> Ink.violet
    else -> Ink.faint
}

fun stateColor(state: String) = when (state) {
    "Ready to accept", "Checking" -> Ink.green
    "Has a question", "Finishing" -> Ink.amber
    "Stuck", "Can't merge" -> Ink.red
    "Working", "Try it out" -> Ink.blue
    "In your session" -> Ink.violet
    else -> Ink.faint
}

private fun style(size: Int, line: Int, weight: FontWeight = FontWeight.Normal) =
    TextStyle(fontSize = size.sp, lineHeight = line.sp, fontWeight = weight)

private val type = Typography(
    titleLarge = style(21, 27, FontWeight.SemiBold),
    titleMedium = style(16, 22, FontWeight.SemiBold),
    titleSmall = style(14, 19, FontWeight.SemiBold),
    bodyLarge = style(16, 23),
    bodyMedium = style(15, 21),
    bodySmall = style(13, 18),
    labelLarge = style(15, 20, FontWeight.SemiBold),
    labelMedium = style(13, 17, FontWeight.Medium),
)

@Composable
fun DibsTheme(content: @Composable () -> Unit) = MaterialTheme(
    colorScheme = darkColorScheme(
        primary = Ink.blue,
        onPrimary = Ink.onColor,
        background = Ink.bg,
        onBackground = Ink.text,
        surface = Ink.panel,
        onSurface = Ink.text,
        onSurfaceVariant = Ink.faint,
        surfaceContainer = Ink.tile,
        surfaceContainerHigh = Ink.tile,
        surfaceContainerLow = Ink.panel,
        outline = Ink.line,
        outlineVariant = Ink.line,
        error = Ink.red,
        inverseSurface = Ink.line,
        inverseOnSurface = Ink.text,
    ),
    typography = type,
) {
    CompositionLocalProvider(LocalContentColor provides Ink.text, content = content)
}
