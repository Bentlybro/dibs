package local.dibs

import local.dibs.ui.look.markdown.Block
import local.dibs.ui.look.markdown.blocks
import local.dibs.ui.look.markdown.inline
import org.junit.Assert.assertEquals
import org.junit.Test

class MarkdownTest {
    @Test
    fun splitsIntoBlocks() {
        val text = "# Title\nOne\ntwo\n\n- a\n  goes on\n  - b\n1. c\n```rust\nlet x;\n\n```\n> said\n> more\n---"
        val want = listOf(
            Block.Heading("Title"),
            Block.Words("One\ntwo"),
            Block.Gap,
            Block.Item(0, "\u2022", "a\ngoes on"),
            Block.Item(1, "\u2022", "b"),
            Block.Item(0, "1.", "c"),
            Block.Code("let x;\n"),
            Block.Quote("said\nmore"),
            Block.Rule,
        )
        assertEquals(want, blocks(text))
    }

    @Test
    fun readsTables() {
        assertEquals(listOf(Block.Table(listOf(listOf("A", "B"), listOf("1", "x|y")))), blocks("| A | B |\n|---|:-:|\n| 1 | x\\|y |"))
        assertEquals(listOf(Block.Words("| just a line |")), blocks("| just a line |"))
        assertEquals("an open fence runs to the end", listOf(Block.Code("a")), blocks("```\na"))
    }

    @Test
    fun marksInsideALine() {
        assertEquals("Be bold, use code and lean", inline("Be **bold**, use `code` and *lean*").text)
        assertEquals("2 * 3 * 4", inline("2 * 3 * 4").text)
        assertEquals("a\nb", inline("a<br>b").text)
    }
}
