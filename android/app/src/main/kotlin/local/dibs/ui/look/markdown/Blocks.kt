package local.dibs.ui.look.markdown

/** The same pieces of Markdown as the window on the PC knows. */
sealed interface Block {
    data class Heading(val text: String) : Block

    /** Lines that belong together. Their line breaks stay. */
    data class Words(val text: String) : Block

    /** `mark` is a bullet or a number. */
    data class Item(val depth: Int, val mark: String, val text: String) : Block

    data class Code(val text: String) : Block

    /** The first row is the header. */
    data class Table(val rows: List<List<String>>) : Block

    data class Quote(val text: String) : Block

    data object Rule : Block

    data object Gap : Block
}

private val item = Regex("""^([-*+]|\d{1,3}[.)]) (.*)$""")
private val heading = Regex("""^#{1,6} +(.*)$""")
private val divider = Regex("""^\|[\s|:-]*-[\s|:-]*$""")

fun blocks(text: String): List<Block> {
    val lines = text.lines()
    val out = mutableListOf<Block>()
    var i = 0
    while (i < lines.size) {
        val line = lines[i++]
        val inner = line.trimStart()
        val depth = (line.length - inner.length) / 2
        val fence = listOf("```", "~~~").find { inner.startsWith(it) }
        val listed = item.find(inner)
        val last = out.lastOrNull()
        when {
            fence != null -> {
                val body = lines.drop(i).takeWhile { it.trim() != fence }
                out += Block.Code(body.joinToString("\n"))
                i += body.size + 1
            }
            isRow(inner) && i < lines.size && divider.matches(lines[i].trim()) -> {
                val body = lines.drop(i + 1).takeWhile { isRow(it.trimStart()) }
                out += Block.Table((listOf(inner) + body).map(::cells))
                i += body.size + 1
            }
            inner.isEmpty() -> if (last != null && last != Block.Gap) out += Block.Gap
            heading.matches(inner) -> out += Block.Heading(heading.find(inner)!!.groupValues[1])
            inner.trimEnd() in listOf("---", "***", "___") -> out += Block.Rule
            listed != null -> out += Block.Item(depth, listed.groupValues[1].let { if (it[0].isDigit()) it else "\u2022" }, listed.groupValues[2])
            inner.startsWith(">") -> {
                val said = inner.drop(1).trimStart()
                if (last is Block.Quote) out[out.lastIndex] = Block.Quote(last.text + "\n" + said) else out += Block.Quote(said)
            }
            last is Block.Words -> out[out.lastIndex] = Block.Words(last.text + "\n" + line)
            // Indented under a bullet: it goes on.
            last is Block.Item && depth > 0 -> out[out.lastIndex] = last.copy(text = last.text + "\n" + inner)
            else -> out += Block.Words(line)
        }
    }
    return out
}

private fun isRow(line: String) = line.startsWith("|") && line.trimEnd().length > 1

/** `\|` is a real bar inside a cell. */
private fun cells(row: String) =
    row.trim().removePrefix("|").removeSuffix("|").replace("\\|", "\u0001").split("|").map { it.trim().replace("\u0001", "|") }
