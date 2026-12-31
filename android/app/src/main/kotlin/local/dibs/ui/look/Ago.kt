package local.dibs.ui.look

fun unixNow() = System.currentTimeMillis() / 1000

fun ago(unixSeconds: Long, now: Long = unixNow()): String {
    val long = since(unixSeconds, now)
    return if (long == "just now") long else "$long ago"
}

/** How long something has been going on. */
fun since(unixSeconds: Long, now: Long = unixNow()): String {
    val s = (now - unixSeconds).coerceAtLeast(0)
    return when {
        s < 60 -> "just now"
        s < 3600 -> "${s / 60}m"
        s < 86_400 -> "${s / 3600}h"
        else -> "${s / 86_400}d"
    }
}

/** How long until then. */
fun left(until: Long, now: Long = unixNow()): String {
    val s = (until - now).coerceAtLeast(0)
    return if (s >= 86_400) "${s / 86_400}d ${s % 86_400 / 3600}h" else "${s / 3600}h ${s % 3600 / 60}m"
}
