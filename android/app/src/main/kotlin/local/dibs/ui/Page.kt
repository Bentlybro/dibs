package local.dibs.ui

/** What fills the screen instead of the board. */
sealed interface Page {
    /** The phone's own settings. */
    data object Settings : Page

    data class Project(val id: Long) : Page

    data class EarlierChats(val project: Long) : Page

    data object AddProject : Page

    data object Dreamports : Page
}
