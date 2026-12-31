package local.dibs.ui.board

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Status
import local.dibs.ui.Model
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press

/** What to do with the cards you picked. It takes the place of the box to write in. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PickedBar(model: Model, p: Project) {
    val cards = p.cards.filter { it.id in model.picked }
    val has = { status: String -> cards.any { it.status == status } }
    Column(Modifier.fillMaxWidth().padding(8.dp).background(Ink.picked, RoundedCornerShape(18.dp)).padding(horizontal = 14.dp, vertical = 8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("${cards.size} picked", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
            IconPress(Icons.Close, "Pick none") { model.picked = emptySet() }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (has(Status.IDEA)) Press("Move to Todo", color = Ink.blue) { model.movePicked(Status.TODO) }
            if (has(Status.TODO)) Press("Back to Ideas") { model.movePicked(Status.IDEA) }
            Press("Archive") { model.movePicked(Status.ARCHIVED) }
        }
    }
}
