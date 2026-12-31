package local.dibs.ui.pages

import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import local.dibs.data.shapes.Inside
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.loaded

/** Look through the folders on the PC and pick one. */
@Composable
fun FolderPicker(model: Model, title: String, from: String, close: () -> Unit, pick: (String) -> Unit) {
    var at by remember { mutableStateOf(from) }
    val loaded by loaded<Inside>(model.hub, "/folders?at=${Uri.encode(at)}")
    val inside = loaded.it
    val up = inside?.up
    PageFrame(title, { if (up != null) at = up else close() }) {
        if (inside != null && inside.at.isNotEmpty()) {
            Text(inside.at, Modifier.padding(horizontal = 8.dp), style = MaterialTheme.typography.bodyMedium)
        }
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            if (up != null) item { Entry("Back up", "", open = { at = up }) }
            items(inside?.folders.orEmpty(), { it.path }) { f ->
                Entry(f.name, "", open = { at = f.path }) { Icon(Icons.Right, null, Modifier.size(18.dp), Ink.faint) }
            }
            if (inside == null || inside.folders.isEmpty()) {
                item { Faint(loaded.problem ?: if (inside == null) "Loading" else "No folders in here.", Modifier.padding(8.dp)) }
            }
            if (inside == null && at.isNotEmpty() && loaded.problem != null) item { Press("Start from the top") { at = "" } }
        }
        Press("Use this folder", Modifier.fillMaxWidth(), Ink.blue, enabled = !inside?.at.isNullOrEmpty()) { inside?.let { pick(it.at) } }
        Press("Cancel", Modifier.fillMaxWidth().padding(bottom = 8.dp), onClick = close)
    }
}
