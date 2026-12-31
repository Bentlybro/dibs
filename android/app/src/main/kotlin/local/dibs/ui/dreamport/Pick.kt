package local.dibs.ui.dreamport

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
import local.dibs.data.shapes.DreamportChoices
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Loaded
import local.dibs.ui.look.Pills
import local.dibs.ui.look.Press
import local.dibs.ui.look.ago
import local.dibs.ui.pages.Entry
import local.dibs.ui.pages.Field
import local.dibs.ui.pages.PageFrame

/** Which game is it for, or which project do you have already? */
@Composable
fun Pick(choices: Loaded<DreamportChoices>, onlyGames: Boolean, close: () -> Unit, browse: (String) -> Unit, pick: (Chosen) -> Unit) {
    var having by remember { mutableStateOf(false) }
    var search by remember { mutableStateOf("") }
    val worlds = having && !onlyGames
    PageFrame("Dreamports", close) {
        if (!onlyGames) {
            Pills(listOf(false to "Start a new one", true to "Bring in one I have"), having) {
                having = it
                search = ""
            }
        }
        Faint(if (worlds) "Which project? The ones you used Claude in last come first." else "Which game? These are the ones Steam has installed.", Modifier.padding(horizontal = 8.dp))
        Field(search, if (worlds) "Search your worlds" else "Search your games") { search = it }
        val find = search.trim().lowercase()
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            val all = choices.it
            if (all == null) item { Faint(choices.problem ?: "Loading") }
            if (worlds) {
                if (all?.worlds?.isEmpty() == true) item { Faint("None known yet. Pick the first one's folder below.") }
                items(all?.worlds.orEmpty().filter { find in it.name.lowercase() }, { it.path }) { w ->
                    Entry(w.name, w.lastUsed?.let { "Claude, ${ago(it)}" }.orEmpty(), open = { pick(Chosen(folder = w.path)) })
                }
            } else {
                // Some games share one folder, so the folder alone isn't a key.
                items(all?.games.orEmpty().filter { find in it.name.lowercase() }, { it.name + it.path }) { g ->
                    Entry(g.name, "", open = { pick(Chosen(game = g.path)) })
                }
            }
        }
        Press("Not in the list? Pick its folder", Modifier.fillMaxWidth().padding(bottom = 8.dp), icon = Icons.Folder) { browse(if (worlds) "folder" else "game") }
    }
}
