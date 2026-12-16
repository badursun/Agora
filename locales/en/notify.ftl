# Notification text, rendered in the recipient's locale (docs/design/notifications.md). Plain words, no internal terms.

notify-agent-blocked = { $agent } needs you.
notify-agent-done = { $agent } finished.
notify-approval-requested = { $agent } is asking for your OK.
notify-task-completed = A task was completed: { $task }.
notify-node-offline = { $machine } went offline.
notify-budget-threshold = Spending reached { $percent }% of your budget.
notify-update-available = An update is available: { $version }.
notify-digest =
    { $count ->
        [one] 1 update while you were away.
       *[other] { $count } updates while you were away.
    }
notify-pair-requested = { $count ->
    [one] A request to join your Agora is waiting. Open Agora to compare the number and answer it.
   *[other] { $count } requests to join your Agora are waiting. Open Agora to compare the numbers and answer them.
}
notify-title = Agora
notify-test = Agora notifications work.
notify-desktop-approvals =
    { $count ->
        [one] A request needs your OK.
       *[other] { $count } requests need your OK.
    }

# ADR-0193 (fork): the machine's Telegram bot, writing to the owner. Plain text, no formatting.
telegram-question-head = { $machine } · { $project } · { $agent } asks:
telegram-question-task = Card: { $task }
telegram-question-reason = Why: { $reason }
telegram-question-foot = Reply to this message to answer.
telegram-answered = Sent to { $agent }.
telegram-answered-elsewhere = Answered in Agora.
telegram-withdrawn = Withdrawn: the agent no longer needs an answer.
telegram-not-a-reply = Reply to a question's message to answer it. This one is not an open question.
telegram-not-delivered = Your answer could not be delivered. Answer it in Agora.
telegram-test = This bot is connected to { $machine }. Leaders' questions will arrive here.
telegram-desk-head-approval = { $machine } · { $project } · { $agent } finished a card and waits for you to accept it:
telegram-desk-head-person = { $machine } · { $project } · { $agent } waits on you:
telegram-desk-time = Held for { $minutes } min.
telegram-desk-checklist = Checklist [done reviewer leader]:
telegram-desk-foot = Press Approve or Reject, or reply to this message: "onay" approves, "red <why>" rejects, anything else is a note on the card.
telegram-desk-approve = Approve
telegram-desk-reject = Reject
telegram-desk-ask-reason = Why? Reply to this message with the reason.
telegram-desk-approved = Approved; the agent is told.
telegram-desk-rejected = Rejected; the agent is told why.
telegram-desk-noted = Written on the card; the agent is told.
telegram-desk-gone = This card no longer waits on you.
