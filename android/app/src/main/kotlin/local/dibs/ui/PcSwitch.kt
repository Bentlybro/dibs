package local.dibs.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Hub
import local.dibs.data.Link
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Pill
import local.dibs.ui.look.Tag

/** Which PC you are looking at, and the others. Only there when you have more than one. */
@Composable
fun PcSwitch(model: Model, modifier: Modifier = Modifier) {
    val pcs by model.pcs.all.collectAsStateWithLifecycle()
    if (pcs.size < 2) return
    var open by remember { mutableStateOf(false) }
    val elsewhere = pcs.filter { it != model.hub }.sumOf { calls(it) }
    Box(modifier) {
        val more: @Composable () -> Unit = {
            if (elsewhere > 0) Tag("$elsewhere", Ink.amber) else Icon(Icons.Down, "Other PCs", Modifier.size(16.dp), Ink.faint)
        }
        Pill(nameOf(model.hub), false, longest = 110.dp, more = { more() }) { open = true }
        DropdownMenu(open, { open = false }, containerColor = Ink.tile) {
            for (hub in pcs) Line(hub, hub == model.hub) {
                open = false
                model.show(hub)
            }
        }
    }
}

@Composable
private fun Line(hub: Hub, here: Boolean, go: () -> Unit) {
    val link by hub.link.collectAsStateWithLifecycle()
    val calls = calls(hub)
    DropdownMenuItem(
        { Text(nameOf(hub), color = if (here) Ink.blue else Ink.text, style = MaterialTheme.typography.bodyLarge) },
        go,
        leadingIcon = { Box(Modifier.size(8.dp).background(if (link == Link.Online) Ink.green else Ink.faint, CircleShape)) },
        trailingIcon = if (calls > 0) ({ Tag("$calls", Ink.amber) }) else null,
    )
}

/** How many things need you there. */
@Composable
private fun calls(hub: Hub): Int {
    val look by hub.look.collectAsStateWithLifecycle()
    return look?.board?.projects?.sumOf { it.calls } ?: 0
}

@Composable
fun nameOf(hub: Hub): String {
    val look by hub.look.collectAsStateWithLifecycle()
    return look?.board?.pc ?: "Your PC"
}
