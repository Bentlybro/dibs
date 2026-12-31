package local.dibs.data

import java.net.URI
import java.net.URLDecoder
import kotlinx.serialization.Serializable

/** What the code on the PC's screen says. */
data class Invite(val addresses: List<String>, val port: Int, val cert: String, val code: String) {
    companion object {
        fun parse(text: String): Invite? = runCatching {
            val uri = URI(text.trim())
            require(uri.scheme == "dibs" && uri.host == "pair")
            val parts = uri.rawQuery.split("&").associate {
                it.substringBefore("=") to URLDecoder.decode(it.substringAfter("="), "UTF-8")
            }
            val addresses = parts.getValue("at").split(",").filter { it.isNotBlank() }
            val cert = parts.getValue("cert")
            require(addresses.isNotEmpty() && cert.length == 64)
            Invite(addresses, parts.getValue("port").toInt(), cert, parts.getValue("code"))
        }.getOrNull()
    }
}

private const val MOST_ADDRESSES = 16

/** The PC this phone is paired with. */
@Serializable
data class Pc(val addresses: List<String>, val port: Int, val cert: String, val key: String) {
    /** Add new addresses but keep the old: Tailscale may only be off for now. */
    fun alsoAt(more: List<String>) = copy(addresses = (more + addresses).distinct().take(MOST_ADDRESSES))
}
