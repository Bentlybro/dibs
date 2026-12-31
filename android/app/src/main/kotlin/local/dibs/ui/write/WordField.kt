package local.dibs.ui.write

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import local.dibs.ui.Draft
import local.dibs.ui.look.Ink

/** A box that grows with what you write. */
@Composable
fun WordField(draft: Draft, hint: String, modifier: Modifier = Modifier) = TextField(
    draft.text,
    draft::write,
    modifier.fillMaxWidth().heightIn(max = 180.dp),
    textStyle = MaterialTheme.typography.bodyLarge,
    placeholder = { Text(hint, color = Ink.faint, style = MaterialTheme.typography.bodyLarge) },
    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
    shape = RoundedCornerShape(12.dp),
    colors = fieldColors(),
)

@Composable
fun fieldColors() = TextFieldDefaults.colors(
    focusedContainerColor = Ink.field,
    unfocusedContainerColor = Ink.field,
    focusedIndicatorColor = Color.Transparent,
    unfocusedIndicatorColor = Color.Transparent,
)
