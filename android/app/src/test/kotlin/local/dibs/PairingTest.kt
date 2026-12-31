package local.dibs

import local.dibs.data.Invite
import local.dibs.data.Pc
import local.dibs.data.shapes.json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairingTest {
    private val cert = "ab".repeat(32)

    @Test
    fun readsTheCodeOnScreen() {
        val invite = Invite.parse("dibs://pair?at=192.168.0.10,100.92.1.2&port=8757&cert=$cert&code=xyz")!!
        assertEquals(listOf("192.168.0.10", "100.92.1.2"), invite.addresses)
        assertEquals(8757 to "xyz", invite.port to invite.code)
    }

    @Test
    fun otherCodesAreRefused() {
        for (bad in listOf("", "https://example.com", "dibs://pair?at=&port=1&cert=$cert&code=x", "dibs://pair?at=1.2.3.4&port=1&cert=short&code=x")) {
            assertNull(bad, Invite.parse(bad))
        }
    }

    @Test
    fun aPairingCanBeSaved() {
        val pc = Pc(listOf("192.168.0.10"), 8757, cert, "k")
        assertEquals(pc, json.decodeFromString<Pc>(json.encodeToString(pc)))
    }

    @Test
    fun aMissingAddressIsNotForgotten() {
        val pc = Pc(listOf("192.168.0.10", "100.92.1.2"), 1, cert, "k")
        assertEquals(listOf("192.168.0.77", "192.168.0.10", "100.92.1.2"), pc.alsoAt(listOf("192.168.0.77", "192.168.0.10")).addresses)
    }
}
