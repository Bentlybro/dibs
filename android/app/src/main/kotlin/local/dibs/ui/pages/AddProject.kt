package local.dibs.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Acts
import local.dibs.data.shapes.UsedFolder
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.Tag
import local.dibs.ui.look.ago
import local.dibs.ui.look.loaded

/** The folders you already use Claude Code in, one tap each. */
@Composable
fun AddProject(model: Model) {
    val look by model.hub.look.collectAsStateWithLifecycle()
    val loaded by loaded<List<UsedFolder>>(model.hub, "/used-folders", look?.board?.projects?.size)
    var picking by remember { mutableStateOf(false) }
    if (picking) {
        return FolderPicker(model, "Pick a project folder", "", { picking = false }) {
            model.press(Acts.addProject(it)) { model.page = null }
        }
    }
    PageFrame("Add your projects", { model.page = null }) {
        Faint("Folders you've used Claude Code in, newest first. Workers start only when you say so.", Modifier.padding(horizontal = 8.dp))
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            val folders = loaded.it
            if (folders.isNullOrEmpty()) item { Faint(loaded.problem ?: if (folders == null) "Loading" else "None found. Pick a folder yourself.", Modifier.padding(8.dp)) }
            items(folders.orEmpty(), { it.path }) { f ->
                Entry(f.name, "${ago(f.lastUsed)}, ${f.path}") {
                    if (f.added) Tag("Added", Ink.green) else Press("Add", color = Ink.blue, icon = Icons.Plus) { model.press(Acts.addProject(f.path)) }
                }
            }
        }
        Press("Pick another folder", Modifier.fillMaxWidth().padding(bottom = 8.dp), icon = Icons.Folder) { picking = true }
    }
}
