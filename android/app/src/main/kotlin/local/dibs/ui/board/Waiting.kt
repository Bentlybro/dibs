package local.dibs.ui.board

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.dibs.data.Hub
import local.dibs.data.Letter
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.Tag

/** Something you wrote that hasn't reached the PC yet. */
@Composable
fun Waiting(letter: Letter, hub: Hub) = Column(
    Modifier.fillMaxWidth().background(Ink.panel, RoundedCornerShape(12.dp)).padding(12.dp),
    Arrangement.spacedBy(6.dp),
) {
    Text(letter.text.ifEmpty { "Picture" }, style = MaterialTheme.typography.bodyMedium, maxLines = 3, overflow = TextOverflow.Ellipsis)
    if (letter.problem.isEmpty()) {
        Tag("Waiting to send", Ink.amber)
    } else {
        Text(letter.problem, color = Ink.red, style = MaterialTheme.typography.bodySmall)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Press("Try again") { hub.retry(letter.id) }
            Press("Throw away") { hub.outbox.drop(letter.id) }
        }
    }
}
