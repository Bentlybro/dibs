package local.dibs.ui.pages

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import local.dibs.ui.look.IconPress
import local.dibs.ui.look.Icons

/** A page with a name and a way back, never wider than is nice to read. */
@Composable
fun PageFrame(title: String, back: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    BackHandler(onBack = back)
    Box(Modifier.fillMaxSize(), Alignment.TopCenter) {
        Column(Modifier.widthIn(max = 640.dp).fillMaxSize().padding(horizontal = 12.dp), Arrangement.spacedBy(10.dp)) {
            Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                IconPress(Icons.Back, "Back", onClick = back)
                Text(title, style = MaterialTheme.typography.titleLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            content()
        }
    }
}

/** The part of a page that scrolls. */
@Composable
fun ColumnScope.Scrolling(content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(start = 8.dp, end = 8.dp, bottom = 24.dp),
    Arrangement.spacedBy(10.dp),
    content = content,
)

@Composable
fun Ask(words: String) = Text(words, Modifier.padding(top = 10.dp), style = MaterialTheme.typography.titleMedium)
