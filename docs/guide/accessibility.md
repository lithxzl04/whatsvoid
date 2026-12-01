# Screen readers

WhatsVoid announces confirmations, errors, connection changes and history loading
through the screen reader without moving focus. While the app is locked, only
connection and history changes are announced.

Each message, or album, is exposed as one item that reads its sender, text,
time and delivery status, then any quote, forward, edit and reactions; the
first message of a day starts with the day and the first unread one with
Unread.

The messages form one list, named for the chat, such as "Messages with Ada" or
"Messages in Rust Berlin", and each message, or album, reports its position in
it. The list is a single Tab stop: Alt+2 also moves there.
In the list, Up and Down move one item, Home and End go to the oldest loaded
and the newest message, and PgUp and PgDn move about a screen; Home on the
oldest loaded message loads older history. The current message stays put when
new messages arrive, and follows when WhatsVoid itself takes you to a message:
the next voice message playing on, a quoted message, or a search result. After
keyboard navigation it is outlined like any other focused control.

Shift+F10 opens the current message's menu with focus on its first item; Tab,
Shift+Tab, Up and Down move through the menu, and Escape closes it and returns
to the list. The Applications key does not work yet: egui does not report it.
In this menu, as in any other, typing a letter moves to the next item whose
name starts with it without choosing it, and the same letter again moves on.
Opened from the keyboard, the menu also lists a card's buttons, so none of them
needs the pointer, and what is about the message rather than in it: going to
the replied message and the sender's info in a group. The right-click menu is
unchanged. In the list, R replies to the current message and moves to the
message input, E reacts to it, C copies its text (or a downloaded picture), F
forwards it, G goes to the message it replies to, Delete asks to delete it for
you, and Shift+Delete asks to delete it for
everyone, with the same dialog as the menu, when that is allowed; otherwise it
says why.
These keys wait while the chat selects messages. A call in the chat has only a
menu to call back, which Space and Enter open too.

In the chat view, Tab moves through the message input and its buttons, phone
numbers in messages, chat search, the chat info panel, the message list, the
rail, the chat list's header, search and the chat filters, then returns to the
input. Shift+Tab goes back; hidden controls are skipped. Single messages,
reactions and chat rows are not stops. The React, Reply and Forward buttons
that appear beside a hovered message are for the pointer only; keyboard and
screen-reader users reach them from the message menu. Alt+Up/Down switches
conversations.

---

← [Notifications and the tray](notifications.md) · [Docs home](../README.md) · [Settings and files](../reference/settings-and-files.md) →
