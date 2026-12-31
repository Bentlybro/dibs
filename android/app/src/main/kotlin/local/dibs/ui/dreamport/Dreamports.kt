package local.dibs.ui.dreamport

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import local.dibs.data.shapes.DreamportChoices
import local.dibs.data.shapes.DreamportPlan
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.loaded
import local.dibs.ui.pages.FolderPicker
import local.dibs.ui.pages.PageFrame

/** What you chose so far. The PC fills in the rest. */
data class Chosen(val folder: String? = null, val game: String? = null)

/** Start a new Dreamport, or bring in one you already have. */
@Composable
fun Dreamports(model: Model) {
    val choices by loaded<DreamportChoices>(model.hub, "/dreamport/choices")
    var chosen by remember { mutableStateOf(Chosen()) }
    var picking by remember { mutableStateOf<String?>(null) }
    var again by remember { mutableStateOf(false) }
    val done = { model.page = null }
    when (picking) {
        "game" -> return FolderPicker(model, "Pick the game's folder", "", { picking = null }) {
            chosen = chosen.copy(game = it)
            picking = null
            again = false
        }
        "folder" -> return FolderPicker(model, "Pick the project", chosen.folder.orEmpty(), { picking = null }) {
            chosen = chosen.copy(folder = it)
            picking = null
        }
    }
    if (chosen == Chosen() || again) {
        return Pick(choices, onlyGames = again, close = { if (again) again = false else done() }, browse = { picking = it }) {
            chosen = Chosen(it.folder ?: chosen.folder, it.game ?: chosen.game)
            again = false
        }
    }
    val asked = listOfNotNull(chosen.folder?.let { "folder=${Uri.encode(it)}" }, chosen.game?.let { "game=${Uri.encode(it)}" })
    val plan by loaded<DreamportPlan>(model.hub, "/dreamport/plan?${asked.joinToString("&")}")
    val filled = plan.it ?: return PageFrame("Dreamports", { chosen = Chosen() }) { Faint(plan.problem ?: "Looking at it...") }
    Form(model, filled, back = { chosen = Chosen() }, changeGame = { again = true }, changeFolder = { picking = "folder" })
}
