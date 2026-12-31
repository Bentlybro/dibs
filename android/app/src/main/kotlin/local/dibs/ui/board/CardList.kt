package local.dibs.ui.board

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.snapshots.SnapshotStateMap
import androidx.compose.runtime.toMutableStateMap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.columnColor

private val order = listOf(Status.NEEDS_YOU, Status.DOING, Status.TODO, Status.IDEA, Status.DONE)

/** What matters now is open. The rest is one tap away. */
private val openAtFirst = setOf(Status.NEEDS_YOU, Status.DOING, Status.TODO)

private val mapSaver = listSaver<SnapshotStateMap<String, Boolean>, Any>(
    save = { map -> map.flatMap { listOf(it.key, it.value) } },
    restore = { it.chunked(2).map { (k, v) -> k as String to v as Boolean }.toMutableStateMap() },
)

/** One project in a narrow space: the columns under each other. */
@Composable
fun CardList(model: Model, p: Project, modifier: Modifier) {
    val open = rememberSaveable(saver = mapSaver) { mutableStateMapOf() }
    LazyColumn(modifier.fillMaxWidth(), contentPadding = PaddingValues(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (s in order) section(model, p, s, open[s] ?: (s in openAtFirst)) { open[s] = it }
    }
}

private fun LazyListScope.section(model: Model, p: Project, status: String, open: Boolean, setOpen: (Boolean) -> Unit) {
    val count = howMany(p, status)
    // These two always show, so an empty one is an answer too.
    val always = status == Status.NEEDS_YOU || status == Status.DOING
    if (count == 0 && !always) return
    item(key = status) { Header(status, count, open) { setOpen(!open) } }
    if (!open) return
    if (count == 0) item(key = "$status none") { Faint(emptyText(status), Modifier.padding(start = 4.dp)) }
    tiles(model, p, status)
}

/** Everything in one column: questions first, then cards. */
fun LazyListScope.tiles(model: Model, p: Project, status: String) {
    if (status == Status.NEEDS_YOU) items(p.questions, { "question ${it.id}" }) { QuestionTile(model, p.id, it) }
    val cards = p.inColumn(status)
    items(cards, { it.id }) { c -> CardTile(model, c) { model.openCard(c.id) } }
    val older = p.count(status) - cards.size
    if (older > 0) item(key = "$status older") { Faint("$older older ones are on your PC.", Modifier.padding(start = 4.dp)) }
}

fun howMany(p: Project, status: String) = if (status == Status.NEEDS_YOU) p.calls else p.count(status)

fun emptyText(status: String) = when (status) {
    Status.IDEA -> "Loose thoughts wait here."
    Status.TODO -> "Workers take cards from here."
    Status.DOING -> "Nobody is working right now."
    Status.NEEDS_YOU -> "Nothing needs you."
    else -> "Finished cards land here."
}

@Composable
private fun Header(status: String, count: Int, open: Boolean, toggle: () -> Unit) = Row(
    Modifier.fillMaxWidth().clickable(onClick = toggle).heightIn(min = 42.dp).padding(horizontal = 4.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
) {
    Text(Status.name(status), color = columnColor(status), style = MaterialTheme.typography.titleMedium)
    Faint("$count", Modifier.weight(1f))
    Icon(if (open) Icons.Down else Icons.Right, if (open) "Hide" else "Show", Modifier.size(18.dp), Ink.faint)
}
