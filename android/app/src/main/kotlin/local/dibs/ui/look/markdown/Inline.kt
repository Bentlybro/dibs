package local.dibs.ui.look.markdown

import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import local.dibs.ui.look.Ink

/** `**bold**`, `` `code` `` and `*italic*`, but not "2 * 3 * 4". */
private val marks = Regex("""\*\*(.+?)\*\*|`([^`]+)`|\*([^*\s](?:[^*]*[^*\s])?)\*""")
private val breaks = Regex("""<br ?/?>""", RegexOption.IGNORE_CASE)

/** Bold, italics and code inside a line. */
fun inline(raw: String): AnnotatedString = buildAnnotatedString {
    val text = raw.replace(breaks, "\n")
    var at = 0
    for (m in marks.findAll(text)) {
        append(text.substring(at, m.range.first))
        val (bold, code, slanted) = m.destructured
        when {
            bold.isNotEmpty() -> withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append(bold.replace("`", "")) }
            code.isNotEmpty() -> withStyle(SpanStyle(fontFamily = FontFamily.Monospace, color = Ink.blue)) { append(code) }
            else -> withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { append(slanted) }
        }
        at = m.range.last + 1
    }
    append(text.substring(at))
}
