package local.dibs.ui.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Acts
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Line
import local.dibs.data.shapes.Project
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.Pulse
import local.dibs.ui.look.loaded

/** The planner chat. */
@Composable
fun ChatPane(model: Model, board: Board, p: Project, modifier: Modifier) {
    if (p.chat.isEmpty() && p.planner == null) {
        return Box(modifier.fillMaxSize().padding(24.dp), Alignment.Center) {
            Faint("Tell the planner what you want for ${p.name}. It turns your words into cards.")
        }
    }
    var all by remember(p.id) { mutableStateOf(false) }
    val older = if (all) loaded<List<Line>>(model.hub, "/project/${p.id}/chat").value.it else null
    val first = p.chat.firstOrNull()?.id ?: Long.MAX_VALUE
    val lines = older.orEmpty().filter { it.id < first } + p.chat
    // Newest at the bottom. New lines pull you down, unless you are reading
    // further up; your own always do.
    val list = rememberLazyListState()
    val newest = p.chat.lastOrNull()
    LaunchedEffect(p.id, newest?.id, p.planner != null) {
        if (newest?.who == "you" || list.firstVisibleItemIndex <= 2) list.animateScrollToItem(0)
    }
    LazyColumn(
        modifier.fillMaxSize(),
        list,
        reverseLayout = true,
        contentPadding = PaddingValues(14.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp, Alignment.Bottom),
    ) {
        if (p.planner != null) item(key = "busy") { Busy(model, p) }
        items(lines.asReversed(), { it.id }) { Said(model, board, p, it) }
        item(key = "top") { if (p.moreChat && !all) Press("Show earlier") { all = true } else Faint("Planner for ${p.name}") }
    }
}

@Composable
private fun Busy(model: Model, p: Project) = Row(
    horizontalArrangement = Arrangement.spacedBy(10.dp),
    verticalAlignment = Alignment.CenterVertically,
) {
    val now by model.hub.now.collectAsStateWithLifecycle()
    Pulse(Ink.violet)
    Faint(now.planners[p.id] ?: p.planner.orEmpty(), Modifier.weight(1f, fill = false), lines = 1)
    Press("Stop") { model.press(Acts.stopPlanner(p.id)) }
}
