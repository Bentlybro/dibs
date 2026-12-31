package local.dibs.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Project
import local.dibs.ui.look.Confirm
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.MenuLine
import local.dibs.ui.look.Pill
import local.dibs.ui.look.Press
import local.dibs.ui.look.Pulse

/** What you can do with the open project. `roomy` when it has the whole inside screen. */
@Composable
fun ProjectBar(model: Model, board: Board, p: Project, roomy: Boolean) = Row(
    Modifier.fillMaxWidth().padding(start = 12.dp, end = 4.dp, top = 6.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
) {
    Pill("Cards", !model.chat) { model.chat = false }
    Pill("Planner", model.chat, more = { if (p.planner != null) Pulse(Ink.violet) }) {
        model.openCard(null)
        model.chat = true
    }
    Spacer(Modifier.weight(1f))
    Workers(model, p)
    if (!board.canDoMore) return@Row
    if (roomy) {
        Press("Earlier chats", icon = Icons.Chat) { model.page = Page.EarlierChats(p.id) }
        Press("Project settings", icon = Icons.Sliders) { model.page = Page.Project(p.id) }
    }
    ProjectMenu(model, p)
}

@Composable
fun Workers(model: Model, p: Project) = Press(
    if (p.running) "Pause" else "Start",
    color = if (p.running) null else Ink.green,
    icon = if (p.running) Icons.Pause else Icons.Play,
    says = if (p.running) "Pause workers" else "Start workers",
) { model.press(Acts.running(p.id, !p.running)) }

@Composable
private fun ProjectMenu(model: Model, p: Project) = Box {
    var open by remember { mutableStateOf(false) }
    var sure by remember { mutableStateOf(false) }
    IconPress(Icons.More, "More") { open = true }
    DropdownMenu(open, { open = false }, containerColor = Ink.tile) {
        MenuLine("Project settings", Icons.Sliders) {
            open = false
            model.page = Page.Project(p.id)
        }
        MenuLine("Earlier chats", Icons.Chat) {
            open = false
            model.page = Page.EarlierChats(p.id)
        }
        MenuLine("New planner chat", Icons.Plus) {
            open = false
            sure = true
        }
    }
    if (sure) {
        Confirm("Start a new chat?", "This clears the planner's chat and its memory of it. Your cards stay.", "New chat", { sure = false }) {
            model.press(Acts.newChat(p.id)) { model.chat = true }
        }
    }
}
