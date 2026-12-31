package local.dibs.ui.look

import androidx.compose.foundation.layout.size
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp

@Composable
fun MenuLine(name: String, icon: ImageVector? = null, go: () -> Unit) = DropdownMenuItem(
    { Text(name, style = MaterialTheme.typography.bodyLarge) },
    go,
    leadingIcon = icon?.let { { Icon(it, null, Modifier.size(20.dp), Ink.faint) } },
)
