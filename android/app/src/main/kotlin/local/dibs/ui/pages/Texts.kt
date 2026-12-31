package local.dibs.ui.pages

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import local.dibs.data.Acts
import local.dibs.data.shapes.ProjectSettings
import local.dibs.ui.Model

/** The settings you type. They are saved when you leave the page, if you changed them. */
class Texts(private val model: Model, private val project: Long) {
    private var before: ProjectSettings? = null
    var notes by mutableStateOf("")
    var branch by mutableStateOf("")

    /** Once: what you typed since is newer. */
    fun fill(s: ProjectSettings) {
        if (before != null) return
        before = s
        notes = s.notes
        branch = s.branch
    }

    fun save() {
        val s = before ?: return
        val changes = listOfNotNull(
            ("notes" to notes).takeIf { notes != s.notes },
            ("branch" to branch).takeIf { branch != s.branch && branch.isNotBlank() },
        )
        if (changes.isNotEmpty()) model.press(Acts.settings(project, *changes.toTypedArray()))
    }
}
