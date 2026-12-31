package local.dibs.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.ProjectSettings
import local.dibs.ui.Model
import local.dibs.ui.look.ChoiceTile
import local.dibs.ui.look.Confirm
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Pills
import local.dibs.ui.look.Press
import local.dibs.ui.look.loaded

/** A few plain questions about one project. Whatever you pick is kept right away. */
@Composable
fun ProjectPage(model: Model, p: Project) {
    var tries by remember { mutableStateOf(0) }
    val loaded by loaded<ProjectSettings>(model.hub, "/project/${p.id}/settings", tries)
    val save: (Array<out Pair<String, Any>>) -> Unit = { model.press(Acts.settings(p.id, *it), after = { tries++ }) }
    var picking by remember { mutableStateOf<String?>(null) }
    val s = loaded.it
    when (picking) {
        "docs" -> return FolderPicker(model, "Pick the docs folder", s?.docs.orEmpty(), { picking = null }) {
            save(arrayOf("docs" to it))
            picking = null
        }
        "game" -> return FolderPicker(model, "Pick the game's folder", s?.game.orEmpty(), { picking = null }) {
            save(arrayOf("game" to it))
            picking = null
        }
    }
    val texts = remember(p.id) { Texts(model, p.id) }
    val back = {
        texts.save()
        model.page = null
    }
    PageFrame(p.name, back) {
        if (s == null) return@PageFrame Faint(loaded.problem ?: "Loading", Modifier.padding(8.dp))
        Scrolling {
            Main(p, s, save, { picking = it })
            More(s, save, texts)
            Remove(model, p)
        }
    }
}

@Composable
private fun Main(p: Project, s: ProjectSettings, save: (Array<out Pair<String, Any>>) -> Unit, pick: (String) -> Unit) {
    Faint(p.path)
    Ask("When a card is finished")
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        ChoiceTile("Ask me", "You look, then press Accept.", !s.autoAccept) { save(arrayOf("auto_accept" to false)) }
        ChoiceTile("Just keep going", "Checked work goes straight in.", s.autoAccept) { save(arrayOf("auto_accept" to true)) }
    }
    Ask("What is this project?")
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        val what = if (s.canCopy) "Several cards at the same time." else "Needs a git repo with a commit."
        ChoiceTile("Code", what, s.copies, s.canCopy) { save(arrayOf("mode" to ProjectSettings.COPIES)) }
        ChoiceTile("Unity, Blender, other", "One card at a time.", !s.copies) { save(arrayOf("mode" to ProjectSettings.SHARED)) }
    }
    if (s.copies) {
        Ask("How many Claudes at once?")
        Pills((1..4).map { it to "$it" }, s.workers) { save(arrayOf("workers" to it)) }
        Faint("More is faster, and uses your Claude limit up faster.")
    }
    if (s.game.isNotEmpty()) {
        Ask("This Dreamport reads")
        Place(s.game) { pick("game") }
    }
    Ask("Got docs they should follow?")
    Place(s.docs, clear = { save(arrayOf("docs" to "")) }) { pick("docs") }
    Faint("The planner picks the guides that matter for each card. Workers and checkers read those.")
}

@Composable
private fun More(s: ProjectSettings, save: (Array<out Pair<String, Any>>) -> Unit, texts: Texts) {
    LaunchedEffect(Unit) { texts.fill(s) }
    Ask("Which Claude?")
    Pills(s.models.map { it.key to it.name }, s.model) { save(arrayOf("model" to it)) }
    Ask("How hard should it think?")
    Pills(s.efforts.map { it.key to it.name }, s.effort) { save(arrayOf("effort" to it)) }
    Ask("Anything every worker should know?")
    Field(texts.notes, "For example: always run the tests, never touch the art folder.", 3) { texts.notes = it }
    Ask("Save some of your Claude limit for yourself")
    Pills(listOf(50 to "Half", 75 to "A quarter", 90 to "A little", 100 to "None"), s.pauseAt) { save(arrayOf("pause_at" to it)) }
    Faint("Workers start no new cards past ${s.pauseAt}%. Counts for every project.")
    if (s.copies) {
        Ask("Finished work goes into this git branch")
        Field(texts.branch, s.branch) { texts.branch = it }
    }
}

@Composable
private fun Remove(model: Model, p: Project) {
    var sure by remember { mutableStateOf(false) }
    Press("Remove this project", Modifier.padding(top = 22.dp)) { sure = true }
    if (!sure) return
    Confirm("Remove ${p.name}?", "It leaves the list. Your files and its cards stay, and come back if you add it again.", "Remove", { sure = false }) {
        model.press(Acts.removeProject(p.id)) {
            model.page = null
            model.openProject(null)
        }
    }
}
