package local.dibs.ui.pair

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import local.dibs.ui.Model
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press

@Composable
fun PairScreen(model: Model) = Box(Modifier.fillMaxSize(), Alignment.Center) {
    val context = LocalContext.current
    Column(Modifier.widthIn(max = 420.dp).padding(24.dp), Arrangement.spacedBy(12.dp)) {
        Text("Connect to your PC", style = MaterialTheme.typography.titleLarge)
        for (step in listOf("1. Open dibs on your PC.", "2. Press Phone at the bottom left.", "3. Pick On, then scan the code.")) {
            Text(step, style = MaterialTheme.typography.bodyLarge)
        }
        Press(if (model.pairing) "Connecting..." else "Scan the code", Modifier.fillMaxWidth(), Ink.blue, enabled = !model.pairing) {
            scan(context, model::pair) { model.toast = it }
        }
        Faint("Have both on the same Wi-Fi, or on Tailscale.")
    }
}
