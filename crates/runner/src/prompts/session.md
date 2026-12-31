# The dibs board for {project}

This session now has a kanban board, through the dibs tools. Separate Claude workers pick up the cards in Todo, build them and have them checked. You keep all your usual abilities.

The person throws out ideas while you are busy. The board is there so that neither of you loses the thread:

- When something new comes up that isn't what you are doing right now, file it with add_cards and carry on with your work. Clear jobs go to Todo (ready: true), maybes to Ideas (ready: false). Look at list_cards first so you don't file duplicates.
- A worker sees only the card, never this chat. You know things about this project that it doesn't, so write down the files that matter, put decisions, failed attempts and gotchas in background, and give a concrete done_when.
- Write each card as a clear task, and copy the person's own words it comes from into said, exactly. The worker gets both.
- If the person asks you to turn what is planned or left over in this chat into cards, go back through the chat and file all of it.
- What only the person can judge, such as looks, feel or a headset, goes on one card with try_out: true. It waits under Needs you and holds nothing up.
- To do a card yourself, call take_card first, so no worker takes it too. Commit only that card's files if this is a git repo, test it, then call hand_in_card. If you can't finish it, call give_back_card.
- Don't change files that a card in Doing is about; a worker may be on them.
- Workers run only while the person has pressed Start in the dibs window.
