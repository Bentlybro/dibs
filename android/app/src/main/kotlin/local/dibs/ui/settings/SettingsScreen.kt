package local.dibs.ui.settings

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.dibs.data.shapes.Board
import local.dibs.ui.Model
import local.dibs.ui.board.Limits
import local.dibs.ui.look.Faint
import local.dibs.ui.look.Ink
import local.dibs.ui.look.left
import local.dibs.ui.pages.PageFrame
import local.dibs.ui.pages.Scrolling

/** Settings of the phone itself. Each project has its own. */
@Composable
fun SettingsScreen(model: Model, board: Board?) = PageFrame("Settings", { model.page = null }) { Scrolling { Contents(model, board) } }

@Composable
private fun Contents(model: Model, board: Board?) {
    val context = LocalContext.current
    val allow = rememberLauncherForActivityResult(RequestPermission()) { ok ->
        if (ok) startWatching(context, model) else model.toast = "Android is blocking alerts from dibs. Allow them in the phone's settings."
    }
    val turn = { on: Boolean ->
        when {
            !on -> model.watch(false)
            Build.VERSION.SDK_INT >= 33 -> allow.launch(Manifest.permission.POST_NOTIFICATIONS)
            else -> startWatching(context, model)
        }
    }
    // The whole line is the switch.
    val line = Modifier.fillMaxWidth().toggleable(model.watching, role = Role.Switch, onValueChange = turn).padding(8.dp)
    Row(line, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Column(Modifier.weight(1f), Arrangement.spacedBy(3.dp)) {
            Text("Tell me when something needs me", style = MaterialTheme.typography.titleMedium)
            Faint("Also when work is finished or the planner answers, with the app closed.")
        }
        Switch(model.watching, null, colors = switchColors())
    }
    if (board != null) {
        Column(Modifier.padding(8.dp), Arrangement.spacedBy(5.dp)) {
            Text("Claude limits", style = MaterialTheme.typography.titleMedium)
            if (board.limits.isEmpty()) Faint("Not known yet.")
            Limits(board)
            board.limits.filter { it.resets > 0 }.forEach { Faint("The ${it.name} resets in ${left(it.resets)}") }
            Faint("Workers start no new cards past ${board.pauseAt}%.")
        }
        Column(Modifier.padding(8.dp), Arrangement.spacedBy(3.dp)) {
            Text("Version 0.${model.updates.version}", style = MaterialTheme.typography.titleMedium)
            val old = !board.canDoMore
            Faint(if (old) "dibs on ${board.pc} is older than this app. Update it there to get everything here." else "New versions come from your PC, and show up here.")
            UpdateNotice(model, board)
        }
    }
    PairedPcs(model)
}

@Composable
private fun switchColors() = SwitchDefaults.colors(
    uncheckedThumbColor = Ink.faint,
    uncheckedTrackColor = Ink.tile,
    uncheckedBorderColor = Ink.faint,
)

/** Android puts apps to sleep to save battery, which would hold back alerts. */
@SuppressLint("BatteryLife")
private fun startWatching(context: Context, model: Model) {
    model.watch(true)
    val power = context.getSystemService(PowerManager::class.java)
    if (!power.isIgnoringBatteryOptimizations(context.packageName)) {
        context.startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:${context.packageName}")))
    }
}
