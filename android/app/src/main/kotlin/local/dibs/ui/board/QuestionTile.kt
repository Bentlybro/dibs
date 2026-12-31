package local.dibs.ui.board

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.Question
import local.dibs.ui.Model
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.Tag
import local.dibs.ui.write.WordField

/** A question from the planner, answered with one press. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun QuestionTile(model: Model, project: Long, q: Question) {
    val shape = RoundedCornerShape(10.dp)
    // What you type is kept until you send it.
    val own = remember(q.id) { model.draft("answer ${q.id}") }
    var writing by remember(q.id) { mutableStateOf(q.choices.isEmpty() || !own.isEmpty) }
    Column(
        Modifier.fillMaxWidth().background(Ink.tile, shape).border(BorderStroke(1.dp, Ink.amber.copy(alpha = 0.45f)), shape).padding(13.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        Text(q.text, style = MaterialTheme.typography.titleSmall)
        Tag("The planner asks", Ink.amber)
        Choices(q.choices) { model.answerQuestion(q.id, it) }
        if (writing) WordField(own, "Your answer")
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (writing) {
                Press("Send answer", color = Ink.blue, enabled = !own.isEmpty) { model.answerQuestion(q.id, own.take().first) }
            } else {
                Press("Something else", color = Ink.lifted, plain = true) { writing = true }
            }
            // The planner goes with its own guess.
            Press("Skip") { model.press(Acts.skip(q.id, project)) }
        }
    }
}

/** Longer answers get a line of their own. */
private const val SHORT = 24

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Choices(all: List<String>, pick: (String) -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(8.dp),
    verticalArrangement = Arrangement.spacedBy(4.dp),
) {
    val short = all.all { it.length <= SHORT }
    for (c in all) Press(c, if (short) Modifier else Modifier.fillMaxWidth(), Ink.lifted, plain = true) { pick(c) }
}
