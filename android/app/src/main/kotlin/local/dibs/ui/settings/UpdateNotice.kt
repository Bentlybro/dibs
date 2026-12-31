package local.dibs.ui.settings

import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import local.dibs.data.shapes.Board
import local.dibs.ui.Model
import local.dibs.ui.NoticeBox
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Icons
import local.dibs.ui.look.Ink
import local.dibs.ui.look.Press
import local.dibs.update.Update

/** Your PC has a newer version of this app. One tap gets it. */
@Composable
fun UpdateNotice(model: Model, board: Board, modifier: Modifier = Modifier) {
    val newer = board.app?.takeIf { it > model.updates.version } ?: return
    val state by model.updates.state.collectAsStateWithLifecycle()
    val context = LocalContext.current
    // Android wants you to allow this once, on its own page.
    val allow = rememberLauncherForActivityResult(StartActivityForResult()) { if (model.updates.allowed) model.update() }
    NoticeBox(Ink.blue, modifier) {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f), Arrangement.spacedBy(3.dp)) {
                Text("dibs 0.$newer is ready", style = MaterialTheme.typography.titleMedium)
                Faint(words(state, model.updates.allowed))
            }
            if (state is Update.None || state is Update.Failed) {
                Press("Update", color = Ink.blue, icon = Icons.Download) {
                    if (model.updates.allowed) {
                        model.update()
                    } else {
                        allow.launch(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${context.packageName}")))
                    }
                }
            }
        }
        (state as? Update.Getting)?.let { got -> LinearProgressIndicator({ got.part }, Modifier.fillMaxWidth(), Ink.blue, Ink.line) }
    }
}

private fun words(state: Update, allowed: Boolean) = when (state) {
    is Update.None -> if (allowed) "The app closes, and a notification says when it's back." else "The first time, Android asks you to allow updates from dibs."
    is Update.Getting -> "Getting it from your PC..."
    is Update.Installing -> "Installing. Your phone may ask for your fingerprint first."
    is Update.Failed -> state.why
}
