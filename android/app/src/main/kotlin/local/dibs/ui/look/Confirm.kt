package local.dibs.ui.look

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable

/** For the few things a stray tap shouldn't do. */
@Composable
fun Confirm(title: String, what: String, yes: String, close: () -> Unit, go: () -> Unit) = AlertDialog(
    onDismissRequest = close,
    confirmButton = {
        Press(yes, color = Ink.blue) {
            close()
            go()
        }
    },
    dismissButton = { Press("Cancel", onClick = close) },
    title = { Text(title, style = MaterialTheme.typography.titleLarge) },
    text = { Text(what, style = MaterialTheme.typography.bodyMedium) },
    containerColor = Ink.panel,
)
