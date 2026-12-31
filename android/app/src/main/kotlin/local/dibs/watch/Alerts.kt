package local.dibs.watch

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import local.dibs.MainActivity
import local.dibs.R
import local.dibs.data.shapes.Board
import local.dibs.data.shapes.Card
import local.dibs.data.shapes.Project
import local.dibs.data.shapes.Question
import local.dibs.data.shapes.Status

/** Something worth telling you about. */
sealed interface News {
    data class NeedsYou(val project: Project, val card: Card) : News
    data class Finished(val project: Project, val card: Card) : News
    data class Answered(val project: Project, val text: String) : News
    data class Asked(val project: Project, val question: Question) : News

    /** It was dealt with, here or on the PC. */
    data class Settled(val card: Long) : News

    data class Decided(val question: Long) : News
}

/** What changed between two looks at the board. The first look is never news. */
fun newsBetween(before: Board?, after: Board): List<News> {
    if (before == null) return emptyList()
    return after.projects.flatMap { project ->
        val old = before.project(project.id) ?: return@flatMap emptyList()
        val was = old.cards.associateBy { it.id }
        val cards = project.cards.mapNotNull { card ->
            val then = was[card.id]
            when {
                card.status == Status.NEEDS_YOU && (then?.status != Status.NEEDS_YOU || then.state != card.state) ->
                    News.NeedsYou(project, card)
                card.status == Status.DONE && then?.status == Status.DOING -> News.Finished(project, card)
                card.status != Status.NEEDS_YOU && then?.status == Status.NEEDS_YOU -> News.Settled(card.id)
                else -> null
            }
        }
        val last = project.chat.lastOrNull()
        val answered = project.planner == null && last != null && last.who != "you" && last.id != old.chat.lastOrNull()?.id
        // The last words may arrive a moment before the planner stops.
        val stopped = project.planner == null && old.planner != null && last != null && last.who != "you"
        val asked = project.questions.filter { q -> old.questions.none { it.id == q.id } }.map { News.Asked(project, it) }
        val decided = old.questions.filter { q -> project.questions.none { it.id == q.id } }.map { News.Decided(it.id) }
        cards + asked + decided + if (answered || stopped) listOf(News.Answered(project, last.text)) else emptyList()
    }
}

/** Two PCs can have a card with the same number, so each has its own tag. */
private class From(val pc: String, val name: String?) {
    val tag get() = if (pc.isEmpty()) TAG else "$TAG $pc"
}

private const val TAG = "news"

class Alerts(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)

    init {
        manager.createNotificationChannels(
            listOf(
                NotificationChannel(NEEDS, "Needs you", NotificationManager.IMPORTANCE_HIGH),
                NotificationChannel(NEWS, "Finished work and answers", NotificationManager.IMPORTANCE_DEFAULT),
                NotificationChannel(LINK, "Connection to your PC", NotificationManager.IMPORTANCE_MIN),
            ),
        )
    }

    /** `pc` is where it happened. `name` is for telling several PCs apart. */
    fun tell(news: List<News>, pc: String, name: String?) = news.forEach {
        val from = From(pc, name)
        when (it) {
            is News.NeedsYou -> post(from, NEEDS, it.card.id, "${it.project.name}: ${it.card.state}", it.card.title, it.project, it.card.id)
            is News.Finished -> post(from, NEWS, it.card.id, "${it.project.name}: done", it.card.title, it.project, it.card.id)
            is News.Answered -> post(from, NEWS, -it.project.id, "${it.project.name}: the planner answered", it.text.replace("**", ""), it.project, null)
            is News.Asked -> post(from, NEEDS, of(it.question.id), "${it.project.name}: the planner asks", it.question.text, it.project, null, chat = false)
            is News.Decided -> manager.cancel(from.tag, of(it.question).toInt())
            is News.Settled -> manager.cancel(from.tag, it.card.toInt())
        }
    }

    /** Android closes the app to update it, so say when it's back. */
    fun updated(version: Long) {
        val open = PendingIntent.getActivity(context, UPDATED, Intent(context, MainActivity::class.java), FLAGS)
        manager.notify(TAG, UPDATED, build(NEWS, "dibs is updated", "You have version 0.$version now. Tap to open it.", open).setAutoCancel(true).build())
    }

    /** Cards have their own number, and a planner the project's below zero. */
    private fun of(question: Long) = -1_000_000 - question

    /** Take them all down. True if one of them was waiting for you. */
    fun clear(): Boolean {
        val mine = manager.activeNotifications.filter { it.tag?.startsWith(TAG) == true }
        mine.forEach { manager.cancel(it.tag, it.id) }
        return mine.any { it.notification.channelId == NEEDS }
    }

    private fun post(from: From, channel: String, id: Long, title: String, text: String, project: Project, card: Long?, chat: Boolean = true) {
        val open = Intent(context, MainActivity::class.java).putExtra(PROJECT, project.id).putExtra(CARD, card ?: -1).putExtra(CHAT, chat && card == null).putExtra(PC, from.pc)
            // Android only keeps taps apart by this, not by the rest.
            .setIdentifier("${from.pc} $id")
        val note = build(channel, title, text, PendingIntent.getActivity(context, id.toInt(), open, FLAGS))
            .setAutoCancel(true)
            // On its own, so a tap opens this one and not a bundle.
            .setGroup("${from.pc} $id")
            .setSubText(from.name)
        manager.notify(from.tag, id.toInt(), note.build())
    }

    /** The quiet line Android wants while the app keeps watch. */
    fun watching(connected: Boolean): Notification {
        val open = PendingIntent.getActivity(context, 0, Intent(context, MainActivity::class.java), FLAGS)
        return build(LINK, if (connected) "Connected to your PC" else "Waiting for your PC", "", open).setOngoing(true).build()
    }

    fun update(id: Int, note: Notification) = manager.notify(id, note)

    private fun build(channel: String, title: String, text: String, tap: PendingIntent) =
        Notification.Builder(context, channel)
            .setSmallIcon(R.drawable.ic_note)
            .setColor(context.getColor(R.color.bg))
            .setContentTitle(title)
            .setContentText(text)
            .setStyle(Notification.BigTextStyle().bigText(text))
            .setContentIntent(tap)
            .setOnlyAlertOnce(true)

    companion object {
        const val PROJECT = "project"
        const val CARD = "card"
        const val CHAT = "chat"
        const val PC = "pc"
        private const val UPDATED = -999_999
        private const val NEEDS = "needs"
        private const val NEWS = "news"
        private const val LINK = "link"
        private const val FLAGS = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    }
}
