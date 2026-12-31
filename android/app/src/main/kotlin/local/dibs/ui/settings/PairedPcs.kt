package local.dibs.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.Hub
import local.dibs.data.Link
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Press
import local.dibs.ui.nameOf
import local.dibs.ui.pair.scan

@Composable
fun PairedPcs(model: Model) = Column(Modifier.padding(8.dp), Arrangement.spacedBy(8.dp)) {
    val pcs by model.pcs.all.collectAsStateWithLifecycle()
    val context = LocalContext.current
    Text(if (pcs.size > 1) "Your PCs" else "Your PC", style = MaterialTheme.typography.titleMedium)
    pcs.forEach { One(it) { model.unpair(it) } }
    Press(if (model.pairing) "Connecting..." else "Add another PC", enabled = !model.pairing) {
        scan(context, model::pair) { model.toast = it }
    }
    Faint("In dibs on that PC, press Phone, pick On, and scan its code.")
}

@Composable
private fun One(hub: Hub, disconnect: () -> Unit) = Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
    val link by hub.link.collectAsStateWithLifecycle()
    Column(Modifier.weight(1f)) {
        Text(nameOf(hub), style = MaterialTheme.typography.bodyLarge)
        Faint(if (link == Link.Online) "Connected" else "Can't reach it right now")
    }
    Press("Disconnect") { disconnect() }
}
