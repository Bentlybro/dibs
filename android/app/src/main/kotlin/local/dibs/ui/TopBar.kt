package local.dibs.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Link
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Project
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.MenuLine
import local.dibs.ui.look.Pill
import local.dibs.ui.look.Pulse
import local.dibs.ui.look.Tag

/** All your projects. A dot says how each one is doing; amber means it needs you. */
@Composable
fun TopBar(model: Model, board: Board, link: Link) {
    val list = rememberLazyListState()
    LaunchedEffect(model.project) {
        val at = board.projects.indexOfFirst { it.id == model.project }
        // Bring it into view, with a bit of the one before it.
        if (at >= 0 && list.layoutInfo.visibleItemsInfo.none { it.index == at + 1 }) list.animateScrollToItem(at)
    }
    Row(Modifier.fillMaxWidth().padding(start = 12.dp, end = 4.dp, top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        PcSwitch(model, Modifier.padding(end = 8.dp))
        LazyRow(Modifier.weight(1f), list, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            item { Pill("All", model.project == null) { model.openProject(null) } }
            items(board.projects, { it.id }) { p ->
                Pill(p.name, model.project == p.id, more = { Doing(p) }) { model.openProject(p.id) }
            }
        }
        if (board.canDoMore) AddMenu(model)
        IconPress(Icons.Sliders, "Settings") { model.page = Page.Settings }
    }
    if (link == Link.Offline) {
        Text(
            "Can't reach ${board.pc}. What you write is kept and sent later.",
            Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp),
            Ink.amber,
            style = MaterialTheme.typography.bodySmall,
        )
    }
}

@Composable
private fun Doing(p: Project) {
    when {
        p.working > 0 -> Pulse(Ink.blue)
        p.planner != null -> Pulse(Ink.violet)
        p.calls == 0 -> Box(Modifier.size(7.dp).background(Ink.faint.copy(alpha = 0.6f), CircleShape))
    }
    if (p.calls > 0) Tag("${p.calls}", Ink.amber)
}

@Composable
private fun AddMenu(model: Model) = Box {
    var open by remember { mutableStateOf(false) }
    IconPress(Icons.Plus, "Add") { open = true }
    DropdownMenu(open, { open = false }, containerColor = Ink.tile) {
        MenuLine("Add a project", Icons.Folder) {
            open = false
            model.page = Page.AddProject
        }
        MenuLine("Dreamports", Icons.Cube) {
            open = false
            model.page = Page.Dreamports
        }
    }
}
