package local.dibs.ui.card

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
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.CardDetail
import local.dibs.ui.Model
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.markdown.Markdown
import local.dibs.ui.look.stateColor
import local.dibs.ui.write.Attach
import local.dibs.ui.write.Pictures
import local.dibs.ui.write.WordField

/** The worker's result or question, and your answer to it. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun YourTurn(model: Model, card: CardDetail) {
    val color = stateColor(card.state)
    val shape = RoundedCornerShape(12.dp)
    val question = card.state == "Has a question"
    val review = card.state == "Ready to accept"
    Column(
        Modifier.fillMaxWidth().background(color.copy(alpha = 0.10f), shape).border(BorderStroke(1.dp, color.copy(alpha = 0.35f)), shape).padding(13.dp),
        Arrangement.spacedBy(10.dp),
    ) {
        Text(card.state, color = color, style = MaterialTheme.typography.titleMedium)
        if (card.mergeProblem.isNotEmpty()) Text(card.mergeProblem, color = Ink.red, style = MaterialTheme.typography.bodyMedium)
        Markdown(card.summary)
        if (review && card.checkNotes.isNotEmpty()) Fold("What the checker tested", card.checkNotes)
        if (card.canAccept) {
            Press(if (review) "Accept" else "Accept anyway", Modifier.fillMaxWidth(), Ink.green) {
                model.press(Acts.accept(card.id)) {
                    model.toast = "Accepted"
                    model.openCard(null)
                }
            }
        }
        val reply = model.reply
        WordField(reply, if (question) "Your answer" else if (review) "Want something changed? Say what." else "Tell the worker what to do next.")
        Pictures(reply)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Attach(model, reply)
            val send = if (question) "Send answer" else if (card.canAccept) "Send back" else "Send"
            Press(send, color = if (reply.isEmpty) null else Ink.blue, enabled = !reply.isEmpty) { model.answer(card.id) }
            if (reply.isEmpty && !question && !card.canAccept) {
                Press("Carry on") {
                    reply.write("Carry on where you left off.")
                    model.answer(card.id)
                }
            }
        }
    }
}
