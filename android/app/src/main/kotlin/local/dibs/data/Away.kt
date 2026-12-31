package local.dibs.data

import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Status

/** Shorter than this is a coffee, not being away. */
private const val AWAY = 15 * 60L

/** What happened since you last looked. */
data class Away(val since: Long, val done: List<String>, val questions: Int, val ready: Int, val tries: Int, val stuck: Int) {
    val needsYou get() = questions + ready + tries + stuck > 0

    /** "3 done, 1 question, nothing stuck". */
    val words
        get() = listOfNotNull(
            "${done.size} done",
            questions.takeIf { it > 0 }?.let { if (it == 1) "1 question" else "$it questions" },
            ready.takeIf { it > 0 }?.let { "$it ready to accept" },
            tries.takeIf { it > 0 }?.let { "$it to try out" },
            if (stuck > 0) "$stuck stuck" else "nothing stuck",
        ).joinToString(", ")

    companion object {
        /** Null when you weren't gone long, or nothing happened. What needs you is counted as it is now. */
        fun since(left: Long, now: Long, board: Board): Away? {
            if (left <= 0 || now - left < AWAY) return null
            val cards = board.projects.flatMap { it.cards }
            val waiting = cards.filter { it.status == Status.NEEDS_YOU }
            val finished = cards.filter { it.status == Status.DONE && it.updated > left }.sortedByDescending { it.updated }
            val asked = board.projects.flatMap { it.questions }
            if (finished.isEmpty() && waiting.none { it.updated > left } && asked.none { it.ts > left }) return null
            val questions = waiting.count { it.state == "Has a question" }
            val ready = waiting.count { it.state == "Ready to accept" }
            val tries = waiting.count { it.state == "Try it out" }
            return Away(left, finished.map { it.title }, questions + asked.size, ready, tries, waiting.size - questions - ready - tries)
        }
    }
}
