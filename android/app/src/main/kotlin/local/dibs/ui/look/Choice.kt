package local.dibs.ui.look

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private fun Modifier.choice(on: Boolean, round: Int, enabled: Boolean, pick: () -> Unit): Modifier {
    val shape = RoundedCornerShape(round.dp)
    return clip(shape)
        .background(if (on) Ink.picked else Ink.tile)
        .border(BorderStroke(1.dp, if (on) Ink.blue else Ink.line), shape)
        .selectable(on, enabled = enabled, role = Role.RadioButton, onClick = pick)
}

/** One of a few short options. A name wider than `longest` is cut off. */
@Composable
fun Pill(
    name: String,
    on: Boolean,
    longest: Dp = Dp.Unspecified,
    more: @Composable RowScope.() -> Unit = {},
    pick: () -> Unit,
) = Row(
    Modifier.choice(on, 21, true, pick).heightIn(min = 42.dp).padding(horizontal = 15.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
) {
    Text(
        name,
        Modifier.widthIn(max = longest),
        if (on) Ink.text else Ink.text.copy(alpha = 0.8f),
        style = MaterialTheme.typography.labelLarge,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
    more()
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun <T> Pills(options: List<Pair<T, String>>, now: T, pick: (T) -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(8.dp),
    verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    for ((key, name) in options) Pill(name, key == now) { pick(key) }
}

/** A bigger option that says what it does. */
@Composable
fun RowScope.ChoiceTile(name: String, what: String, on: Boolean, enabled: Boolean = true, pick: () -> Unit) = Column(
    Modifier.weight(1f).alpha(if (enabled) 1f else 0.5f).choice(on, 12, enabled, pick).heightIn(min = 76.dp).padding(13.dp),
    Arrangement.spacedBy(3.dp),
) {
    Text(name, style = MaterialTheme.typography.titleMedium)
    Faint(what)
}
