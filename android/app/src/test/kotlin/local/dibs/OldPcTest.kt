package local.dibs

import local.dibs.data.Acts
import local.dibs.data.shapes.Look
import local.dibs.data.shapes.json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class OldPcTest {
    /** Exactly what dibs sent before the phone could do nearly everything. */
    private val old = """{"rev":"a","board":{"pc":"PC","addresses":["10.0.0.2"],"limits":[{"name":"weekly limit","percent":40}],"pause_at":90,
        "projects":[{"id":1,"name":"game","running":true,"planner":"Reading: a.cs",
        "cards":[{"id":7,"title":"Menu","status":"done","state":"","note":"","live":false,"after":[],"updated":5}],
        "chat":[{"id":1,"who":"you","text":"hi","pictures":0,"sent":true}]}]}}"""

    @Test
    fun anOlderPcStillWorks() {
        val board = json.decodeFromString<Look>(old).board
        assertFalse(board.canDoMore)
        val p = board.projects.single()
        assertEquals(1, p.count("done"))
        assertEquals(0, p.calls)
        assertEquals("Reading: a.cs", p.planner)
    }

    @Test
    fun actsSayWhatThePcExpects() {
        val act = Acts.moveTogether(listOf(1, 2), "todo")
        assertEquals("[1,2]", act["cards"].toString())
        assertEquals("\"move_together\"", act["do"].toString())
        assertEquals("true", Acts.settings(1, "auto_accept" to true)["auto_accept"].toString())
        assertFalse("session" in Acts.startDreamport("a", "b", "c", "d", "", null))
    }
}
