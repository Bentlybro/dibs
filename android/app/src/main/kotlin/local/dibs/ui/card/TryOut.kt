package local.dibs.ui.card

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.ui.look.markdown.Markdown
import local.dibs.ui.look.stateColor
import local.dibs.ui.write.Attach
import local.dibs.ui.write.Pictures
import local.dibs.ui.write.WordField

/** Something for you to try: what to do, what to look at, and how it went. */
@Composable
fun TryOut(model: Model, card: CardDetail) {
    val color = stateColor(card.state)
    val shape = RoundedCornerShape(12.dp)
    val reply = model.reply
    Column(
        Modifier.fillMaxWidth().background(color.copy(alpha = 0.10f), shape).border(BorderStroke(1.dp, color.copy(alpha = 0.35f)), shape).padding(13.dp),
        Arrangement.spacedBy(10.dp),
    ) {
        Text(card.state, color = color, style = MaterialTheme.typography.titleMedium)
        Faint("Whenever you like. The workers carry on without it.", lines = 2)
        if (card.body.isNotEmpty()) Markdown(card.body)
        if (card.doneWhen.isNotEmpty()) {
            Text("What to look at", color = Ink.faint, style = MaterialTheme.typography.titleSmall)
            Markdown(card.doneWhen)
        }
        // With a problem still in the box, one wrong press would lose it.
        Press("It works", Modifier.fillMaxWidth(), Ink.green, enabled = reply.isEmpty) {
            model.press(Acts.accept(card.id)) {
                model.toast = "Done"
                model.openCard(null)
            }
        }
        WordField(reply, "Something wrong? Say what you saw.")
        Pictures(reply)
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Attach(model, reply)
            Press("Report it", color = if (reply.isEmpty) null else Ink.blue, enabled = !reply.isEmpty) { model.answer(card.id) }
        }
    }
}
