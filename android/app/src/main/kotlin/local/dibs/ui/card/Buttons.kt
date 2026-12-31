package local.dibs.ui.card

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import local.dibs.data.Acts
import local.dibs.data.shapes.CardDetail
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press

/** What you can do with a card that nobody is working on. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Buttons(model: Model, card: CardDetail) = FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
    val close = { model.openCard(null) }
    if (card.status == Status.DONE) {
        // It leaves the board. The work stays.
        Press("Archive") { model.press(Acts.archive(card.id), done = close) }
        return@FlowRow
    }
    if (card.status == Status.IDEA) {
        Press("Move to Todo", color = Ink.blue) { model.press(Acts.move(card.id, Status.TODO), done = close) }
    } else {
        Press("Back to Ideas") { model.press(Acts.move(card.id, Status.IDEA), done = close) }
    }
    if (card.rough) {
        Press("Write it up") {
            model.press(Acts.writeUp(card.id)) {
                close()
                model.toast = "The planner turns it into a clear task"
            }
        }
    }
    Press("Archive") { model.press(Acts.move(card.id, Status.ARCHIVED), done = close) }
}
