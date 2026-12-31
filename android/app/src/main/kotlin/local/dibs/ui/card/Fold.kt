package local.dibs.ui.card

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.markdown.Markdown

/** One line that opens up if there is more to read. */
@Composable
fun Fold(
    title: String,
    body: String,
    color: Color = Ink.text,
    time: String = "",
    dot: Color? = null,
    openAtFirst: Boolean = false,
) {
    var open by rememberSaveable { mutableStateOf(openAtFirst) }
    val more = body.isNotEmpty() && body != title
    Column {
        Row(
            Modifier.fillMaxWidth().clickable(more) { open = !open }.heightIn(min = 38.dp).padding(vertical = 5.dp),
            Arrangement.spacedBy(8.dp),
            Alignment.CenterVertically,
        ) {
            if (dot != null) Box(Modifier.size(7.dp).background(dot, CircleShape))
            Text(title, Modifier.weight(1f), color, style = MaterialTheme.typography.bodyMedium)
            if (time.isNotEmpty()) Faint(time)
            if (more) Icon(if (open) Icons.Down else Icons.Right, if (open) "Hide" else "Show", Modifier.size(16.dp), Ink.faint)
        }
        if (open) Markdown(body, Modifier.padding(start = if (dot != null) 15.dp else 0.dp, bottom = 10.dp))
    }
}
