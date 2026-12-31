package local.dibs.ui.look

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

@Composable
fun Faint(text: String, modifier: Modifier = Modifier, lines: Int = Int.MAX_VALUE) =
    Text(text, modifier, Ink.faint, style = MaterialTheme.typography.bodySmall, maxLines = lines, overflow = TextOverflow.Ellipsis)

/** A small coloured label. */
@Composable
fun Tag(text: String, color: Color, modifier: Modifier = Modifier) = Text(
    text,
    modifier.background(color.copy(alpha = 0.16f), RoundedCornerShape(9.dp)).padding(horizontal = 8.dp, vertical = 2.dp),
    color,
    style = MaterialTheme.typography.labelMedium,
    maxLines = 1,
)

/** A dot that breathes, for something happening right now. */
@Composable
fun Pulse(color: Color) {
    val fade by rememberInfiniteTransition(label = "pulse")
        .animateFloat(0.35f, 1f, infiniteRepeatable(tween(900), RepeatMode.Reverse), label = "fade")
    Box(Modifier.size(8.dp).alpha(fade).background(color, CircleShape))
}

/** The main thing to do has a colour; anything else is quiet. */
@Composable
fun Press(
    text: String,
    modifier: Modifier = Modifier,
    color: Color? = null,
    icon: ImageVector? = null,
    enabled: Boolean = true,
    /** For a screen reader, when the word alone doesn't say enough. */
    says: String? = null,
    /** A quiet colour, so the words stay light. They may be long, too. */
    plain: Boolean = false,
    onClick: () -> Unit,
) = Button(
    onClick,
    modifier.heightIn(min = 42.dp).semantics { if (says != null) contentDescription = says },
    enabled,
    shape = RoundedCornerShape(12.dp),
    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
    colors = ButtonDefaults.buttonColors(
        containerColor = color ?: Ink.tile,
        contentColor = if (color != null && !plain) Ink.onColor else Ink.text,
        disabledContainerColor = (color ?: Ink.tile).copy(alpha = 0.3f),
        disabledContentColor = Ink.faint,
    ),
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        if (icon != null) {
            Icon(icon, null, Modifier.size(18.dp))
            Spacer(Modifier.width(8.dp))
        }
        Text(text, style = MaterialTheme.typography.labelLarge, maxLines = if (plain) 4 else 1)
    }
}

@Composable
fun IconPress(icon: ImageVector, name: String, modifier: Modifier = Modifier, tint: Color = Ink.text, onClick: () -> Unit) =
    IconButton(onClick, modifier.size(46.dp)) { Icon(icon, name, Modifier.size(22.dp), tint) }
