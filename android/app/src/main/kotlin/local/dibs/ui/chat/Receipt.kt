package local.dibs.ui.chat

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Line
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press

/** More cards than this fold away behind a button. */
private const val SHOWN = 5

/** "- #12 Fix the door" is card 12 and "Fix the door". */
private val row = Regex("""^- #(\d+) (.*)$""")

/** What really happened on the board, card by card. */
@Composable
fun Receipt(model: Model, board: Board, line: Line) {
    val head = line.text.substringBefore('\n')
    val rest = line.text.substringAfter('\n', "")
    val cards = rest.lines().mapNotNull { row.find(it)?.destructured?.let { (id, title) -> id.toLong() to title } }
    val refused = head.endsWith("not added") || head.endsWith("not changed")
    var all by rememberSaveable { mutableStateOf(false) }
    Column(
        Modifier.fillMaxWidth().border(BorderStroke(1.dp, Ink.line), RoundedCornerShape(10.dp)).padding(horizontal = 12.dp, vertical = 9.dp),
        Arrangement.spacedBy(3.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Icon(if (refused) Icons.Close else Icons.Check, null, Modifier.size(16.dp), if (refused) Ink.amber else Ink.green)
            Text(head, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.titleSmall)
            if (cards.isNotEmpty()) Faint(if (cards.size == 1) "1 card" else "${cards.size} cards")
        }
        if (cards.isEmpty() && rest.isNotEmpty()) Faint(rest)
        for ((id, title) in if (all) cards else cards.take(SHOWN)) {
            Text(
                "#$id  $title",
                Modifier.fillMaxWidth().clickable { model.openCard(board, id) }.padding(vertical = 5.dp),
                Ink.text.copy(alpha = 0.85f),
                style = MaterialTheme.typography.bodySmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (cards.size > SHOWN) Press(if (all) "Show less" else "Show all ${cards.size}") { all = !all }
    }
}
