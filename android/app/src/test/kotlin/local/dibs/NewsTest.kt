package local.dibs

import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Card
import local.dibs.data.shapes.Line
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Question
import local.dibs.watch.News
import local.dibs.watch.newsBetween
import org.junit.Assert.assertEquals
import org.junit.Test

class NewsTest {
    private fun card(status: String, state: String = "") = Card(7, "Menu", status, state, "", false, emptyList(), updated = 0)

    private fun board(vararg cards: Card, planner: String? = null, chat: List<Line> = emptyList(), asks: List<Question> = emptyList()) = Board(
        pc = "PC",
        addresses = emptyList(),
        limits = emptyList(),
        pauseAt = 90,
        projects = listOf(Project(1, "game", running = true, planner = planner, questions = asks, cards = cards.toList(), chat = chat)),
    )

    private fun kinds(before: Board?, after: Board) = newsBetween(before, after).map { it::class.simpleName }

    @Test
    fun tellsYouOnce() {
        val asks = board(card("needs_you", "Has a question"))
        assertEquals(emptyList<String>(), kinds(null, asks))
        assertEquals(listOf("NeedsYou"), kinds(board(card("doing", "Working")), asks))
        assertEquals(emptyList<String>(), kinds(asks, asks))
        assertEquals(listOf("NeedsYou"), kinds(asks, board(card("needs_you", "Ready to accept"))))
    }

    @Test
    fun finishedAndSettled() {
        assertEquals(listOf("Finished"), kinds(board(card("doing")), board(card("done"))))
        assertEquals(listOf("Settled"), kinds(board(card("needs_you", "Stuck")), board(card("doing"))))
    }

    @Test
    fun plannerAnswersWhenItIsDone() {
        val asked = Line(1, 0, "you", "hi", 0, true)
        val said = Line(2, 0, "planner", "Filed **2** cards", 0, true)
        val busy = board(planner = "Thinking", chat = listOf(asked, said))
        assertEquals(emptyList<String>(), kinds(board(chat = listOf(asked)), busy))
        val news = newsBetween(busy, board(chat = listOf(asked, said))).single() as News.Answered
        assertEquals("Filed **2** cards", news.text)
    }

    @Test
    fun aQuestionRingsAndGoesAway() {
        val asks = board(asks = listOf(Question(3, 0, "Which colour?", listOf("Red"))))
        assertEquals(listOf("Asked"), kinds(board(), asks))
        assertEquals(emptyList<String>(), kinds(asks, asks))
        assertEquals(listOf("Decided"), kinds(asks, board()))
    }
}
