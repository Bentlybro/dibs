package local.dibs.ui.write

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.ui.Model
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.MenuLine
import local.dibs.ui.look.Press

/** Always at the bottom: throw anything in, and get on with your day. Small until you use it. */
@Composable
fun WriteBox(model: Model, board: Board, roomy: Boolean) {
    val to = board.project(model.target(board)) ?: return
    val box = model.box
    val focus = LocalFocusManager.current
    var writing by remember { mutableStateOf(false) }
    val aim = @Composable { if (model.project == null) Aim(model, board, to.name) }
    Column(
        Modifier.fillMaxWidth().padding(8.dp).background(Ink.panel, RoundedCornerShape(18.dp)).padding(8.dp)
            .onFocusChanged { writing = it.hasFocus },
        Arrangement.spacedBy(6.dp),
    ) {
        val busy = writing || !box.isEmpty
        Row(verticalAlignment = Alignment.CenterVertically) {
            WordField(box, "What's on your mind?", Modifier.weight(1f))
            // On the small screen these move below once you write, so your words get the width.
            if (roomy || !busy) Attach(model, box)
            if (roomy) aim()
        }
        Pictures(box)
        if (!busy) return@Column
        if (!roomy) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Attach(model, box)
                Spacer(Modifier.weight(1f))
                // With all projects on screen, say where this will go.
                aim()
            }
        }
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp, Alignment.End)) {
            val share = { part: Float -> if (roomy) Modifier else Modifier.weight(part) }
            val send = { toPlanner: Boolean ->
                focus.clearFocus()
                model.send(board, toPlanner)
            }
            Press("Save idea", share(1f), icon = Icons.Plus, enabled = !box.isEmpty) { send(false) }
            Press("Send to planner", share(1.3f), Ink.blue, Icons.Send, !box.isEmpty) { send(true) }
        }
    }
}

@Composable
private fun Aim(model: Model, board: Board, name: String) = Box {
    var open by remember { mutableStateOf(false) }
    Press("For $name", icon = Icons.Down) { open = true }
    DropdownMenu(open, { open = false }, containerColor = Ink.tile) {
        board.projects.forEach { p ->
            MenuLine(p.name) {
                model.aim(p.id)
                open = false
            }
        }
    }
}
