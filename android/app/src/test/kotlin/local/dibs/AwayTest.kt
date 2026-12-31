package local.dibs

import local.dibs.data.Away
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Card
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Question
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AwayTest {
    private val now = 100_000L
    private val left = now - 3600

    private fun card(status: String, state: String, ago: Long) = Card(1, "Card", status, state, "", false, emptyList(), updated = now - ago)

    private fun board(vararg cards: Card, asks: List<Question> = emptyList()) =
        Board(pc = "PC", addresses = emptyList(), limits = emptyList(), pauseAt = 90, projects = listOf(Project(1, "p", running = true, questions = asks, cards = cards.toList(), chat = emptyList())))

    @Test
    fun sumsUpWhatYouMissed() {
        val asks = listOf(Question(1, now - 60, "Red?", emptyList()))
        val old = card("done", "", 9000)
        val away = Away.since(left, now, board(old, card("done", "", 60), card("needs_you", "Stuck", 9000), card("needs_you", "Ready to accept", 60), card("needs_you", "Try it out", 60), asks = asks))!!
        assertEquals("1 done, 1 question, 1 ready to accept, 1 to try out, 1 stuck", away.words)
        assertEquals("1 done, nothing stuck", Away.since(left, now, board(card("done", "", 60)))!!.words)
    }

    @Test
    fun keepsQuietWhenNothingHappened() {
        assertNull("only old news", Away.since(left, now, board(card("done", "", 9000), card("needs_you", "Stuck", 9000))))
        assertNull("a coffee", Away.since(now - 300, now, board(card("done", "", 60))))
        assertNull("the first time", Away.since(0, now, board(card("done", "", 60))))
    }
}
