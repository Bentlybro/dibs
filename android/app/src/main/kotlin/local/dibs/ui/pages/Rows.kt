package local.dibs.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.write.fieldColors

/** One line in a list: a name, a few faint words, and whatever goes on the right. */
@Composable
fun Entry(name: String, about: String, on: Boolean = false, open: (() -> Unit)? = null, right: @Composable RowScope.() -> Unit = {}) = Row(
    Modifier
        .fillMaxWidth()
        .clip(RoundedCornerShape(10.dp))
        .background(if (on) Ink.picked else Ink.tile)
        .clickable(open != null) { open?.invoke() }
        .heightIn(min = 52.dp)
        .padding(horizontal = 13.dp, vertical = 7.dp),
    Arrangement.spacedBy(10.dp),
    Alignment.CenterVertically,
) {
    Column(Modifier.weight(1f)) {
        Text(name, style = MaterialTheme.typography.titleSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
        if (about.isNotEmpty()) Faint(about, lines = 1)
    }
    right()
}

/** A folder on the PC, with a button to pick another. */
@Composable
fun Place(path: String?, about: String = "", clear: (() -> Unit)? = null, pick: () -> Unit) = Entry(path?.ifEmpty { null } ?: "Not picked yet", about) {
    if (!path.isNullOrEmpty() && clear != null) Press("Clear", onClick = clear)
    Press(if (path.isNullOrEmpty()) "Pick" else "Change", onClick = pick)
}

/** A plain box for a few words. */
@Composable
fun Field(text: String, hint: String, lines: Int = 1, write: (String) -> Unit) = TextField(
    text,
    write,
    Modifier.fillMaxWidth(),
    textStyle = MaterialTheme.typography.bodyLarge,
    placeholder = { Text(hint, color = Ink.faint, style = MaterialTheme.typography.bodyLarge) },
    singleLine = lines == 1,
    minLines = lines,
    maxLines = maxOf(lines, 8).takeIf { lines > 1 } ?: 1,
    shape = RoundedCornerShape(12.dp),
    colors = fieldColors(),
)
