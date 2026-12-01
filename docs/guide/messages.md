# Messages

## Writing

Undo and redo in the message field apply to its current chat and account.
Switching chats or accounts, closing a chat, or unlinking clears the editor's
undo history. Saved drafts remain available when you return to their chat.

WhatsVoid reconnects by itself after a lost connection, within about five
seconds once it notices. Text refused while offline goes back to its chat's
composer, unless that chat already has other text there.

Enter sends and Shift+Enter adds a line. Turn off **Enter sends** in Settings
to make Enter add a line and send with Ctrl+Enter.
After five seconds without input, the text cursor stays visible without
blinking; it starts blinking again when you use the window.
The emoji picker stays open while you choose emoji and closes when you send
the text.
`*bold*`, `_italic_`, `~strike~`, and ```` ```monospace ```` ```` format
like WhatsApp, and a message of nothing but emoji shows large. Select text in
the composer and right-click (or press Shift+F10 while it is focused) for
**Bold**, **Italic**, **Strikethrough**, or
**Monospace**. Spaces at the edges of the selection stay outside the markers,
and bold, italic and strikethrough mark each selected line. Formatting keeps
the text selected and can be undone.
A line beginning with `> ` (greater-than and a space) is a block quote.
Without the space, text such as `>.<` stays literal.
Paste text with Ctrl+V or Shift+Insert, as in other
Linux applications.
Use Ctrl+Shift+V to paste only text, even when
the clipboard also offers a picture or copied files. If there is no text,
this shortcut inserts nothing.
Mentions in a group are written with `@`. Choose **all** to mention
everyone when the group's member list is available: the message shows `@all`,
highlighted like any other mention.
Portuguese also accepts `@todos`, and each other language accepts its own
word; the sent message still shows `@all`. In a group of more than 32
people, only admins can mention everyone. People are notified as they are
for any mention. Edits update the visible mentions. Editing an existing `@all`
mention does not notify everyone again; adding `@all` in an edit requests a new
notification. Forwarding or quoting an `@all` message does not notify everyone
again. A forwarded message notifies nobody it mentions: each mention is
written out as the name that person has in WhatsVoid (their contact name, the
name on their profile, or their number).
A group where an unread message mentions you, or everyone, shows **@**
beside its unread count in the chat list, even when muted, and opening it shows
the oldest unread mention. The smiley opens emoji
(searchable), GIFs, and stickers,
including the stickers used on the phone. GIF searches and trending results
load 24 at a time; **Load more** below the grid fetches the next page. A failed
page keeps the earlier results and offers **Retry**; pressing Enter with the
same search also retries that page. GIF search results play when they come into
view and pause when they scroll away.

When you write a new text message with a web link and pause, WhatsVoid fetches
that page, and its picture from wherever the page says it is, directly, through
your proxy if one is set, and shows a preview card above the message box, for the first link. Edits
and captions get no card. The card is sent with the message. WhatsVoid identifies
itself to the site as WhatsVoid, and some sites give no preview to apps they do
not recognise, in which case the message goes out with a plain link. WhatsVoid
never looks up or contacts addresses on this computer or your local network
itself, and refuses links that name one outright. With a proxy set, the proxy
looks up the name instead. Click the cross on the card to send the link without
a preview. If your phone has **Privacy > Advanced > Disable link previews** on,
WhatsVoid makes no previews either, and it makes none until it has read that
setting from your phone.

Right-click a message to reply, react with any emoji, edit, forward, delete, or
check when it was sent, delivered, and read. The reaction row has a **+** that
opens the full emoji picker. Hover over a reaction to see who added it; in
released builds, clicking it adds that reaction or removes your own. When
someone reacts to one of your messages, the chat moves to the top of the list.

**Development builds** show a compact badge with the three most-used reaction
emojis and the total count. Hover for a quick list, or click the badge to see
every person grouped by emoji. Click **You** in that list to remove your
reaction; use React to add or change it.
Editing uses the composer. Press Escape to cancel. If WhatsApp refuses an
edit, the message keeps its earlier text.

**Development builds** also show when your message was delivered and read when
you click its time or ticks, as on WhatsApp.

Forwarding opens a recipient picker. Select up to five writable chats, as on
WhatsApp; a message labelled as forwarded many times goes to one chat at a
time. With one chat selected, **Forward** sends it straight away. With
several, **Review recipients** lists them for you to confirm, and **Back**
returns to the picker without losing the selection. If a destination becomes
locked or read-only, WhatsVoid returns to selection instead of sending a partial
batch. Switching accounts discards the open forwarding selection.
One text, photo or video can also go to **My status**, at the top of the
picker (see [Status](status.md)).
In a large window the dialog takes more of the window, so more recipients fit
at once; it still stays inside a narrow or short one, and searching or changing
the selection does not collapse the list.

Right-click a group message and choose **Reply privately** to open a direct
conversation with its sender while quoting the group message. The quote
survives closing the recipient chat or switching accounts. Locked or
inaccessible source groups hide their quote previews and cannot be used for
sending until authorized again. Deleting the recipient chat discards its
private-reply recovery, including refusals arriving after deletion.

Double-click beside a message, or on its edge, to reply to it. A double-click
on its text still selects the word.

Deleting a message asks which copies to remove. **Delete for everyone**
revokes it through WhatsApp. In **0.19.0**, **Delete for me** removes only this
computer's copy, and individual deletions do not sync to or from your phone.

**Development builds** now sync **Delete for me** with your phone and linked
devices; other people keep their copy. This needs a connection, and the local
copy disappears only after WhatsApp accepts the deletion. Phone deletions sync
here too, and history replay cannot restore deleted messages. Interrupted
requests remain saved for that account and retry when it reconnects, including
when an acknowledgement was lost. Unlinking clears those requests. Confirmed
deletions whose local cleanup failed are repaired on restart or reconnect
without another network request. Neither deletion can be undone.

To delete several messages at once, select them (see
[Selecting messages](#selecting-messages)) and choose **Delete…** in the bar
under the chat, or right-click any selected message. **Delete for everyone** is
offered only when every selected message can still be revoked. The
confirmation shows how many messages it deletes, and each is deleted as it
would be on its own.

**Delete chat** and **Clear chat** already sync in 0.19.0, as described under
[Chats](chats.md#chats).

**Development builds** place a message you send at the time WhatsApp's
server acknowledged it, so a reply no longer sorts above it when this
computer's clock runs ahead. Until the server answers, and for a poll, the
message keeps this computer's time.

**Development builds** preserve edited replies and the phone's order for
messages sent within the same second when loading history. If an earlier
build missed a message or put nearby messages in the wrong order, right-click
a message just after the affected area and choose **Reload earlier messages**.
This asks your phone for up to 50 messages before that point and merges them
into the archive. Edited history snapshots restore the reply even when the
original version was never stored on this computer. Keep your phone online.
Availability depends on what the phone sends; messages deleted for you stay
deleted. This action does not require unlinking your account or clearing the
archive.

## Selecting messages

Choose **Select messages** in the chat's menu (the three dots at the top),
**Select** in a message's menu, or Ctrl-click a
message. As in WhatsApp Web, every message then gets a check box on the left.
Click anywhere on a message's row, its box included, to add or remove it.
Shift-click adds every message up to the one you click, and a drag adds every
message it passes, scrolling when you hold the pointer at the top or bottom
edge. A drag that starts beside the bubbles, off the text, starts a selection
too. A drag over the text outside a selection still selects the text to copy.
**Forward…** sends the selected messages together, in their original
order, and **Delete…** deletes them all. Unticking the last message keeps the selection open; Escape or the
close button ends it. A batch goes out one message at a time, each starting
once the one before it reached WhatsApp, so a picture cannot overtake the
text that came before it. Deleted or unsupported messages, phone-only content,
polls, and interactive messages cannot be selected or forwarded, so they have
no box. If a selected message is deleted, it leaves the selection automatically.
Keyboard focus outlines the box; screen readers identify its message
by sender, time, and a short summary.

## Starred messages

**Development builds** can star messages. Right-click a message and choose
**Star**; once WhatsApp confirms it, a small star shows beside the message's
time. Stars made on your phone or another linked device show up here too, and
the other way round. Stars made before your copy of WhatsVoid followed them are
read from the phone once, the next time it connects. The star near the foot of the rail on the left of the chat list, above
**Archived** and **Settings**, opens
**Starred**, which lists every starred message, newest star first, with its
chat's name and when it was starred. Text shows as written; a photo, video,
document, or voice message shows the same label the chat list uses. Clicking a
row opens the chat at that message, and right-clicking it offers the chat's own
menu, including **Unstar**. Messages from locked chats stay out of the list.
Click **Chats** in the rail, or press Escape, to go back to the chats.

## Pinned messages

**Development builds** can pin a message for everyone in the chat. Choose
**Pin message** in a message's menu; WhatsApp keeps the pin for seven days. A
chat holds three pins at a time, and WhatsVoid refuses a fourth instead of
quietly replacing one. A line under the chat's header shows the newest pin,
with a small bar at its left marking how many pins there are and which one is
shown. Click the line to open that message; the line then moves on to the next
pin, so repeated clicks walk through them all.
A pinned message carries a pin beside its time, and the chat shows a notice
where the pin was made, naming who made it. Pins made on your phone or by
others arrive the same way. A pin leaves when it expires, and a message
deleted here or for everyone stops being a pin, even if its pin arrives
again later.

## Copying

Select and copy any message text. You can begin dragging in the padding around
the text instead of landing precisely on a letter. In long chats, the view
stays in place while you select text. Hold the pointer near the top or bottom
edge to scroll and extend the selection; messages that leave the screen remain
included when you copy. A selection across messages uses WhatsApp's sharing
format:

```
[18:21, 8/30/2026] Ada Lovelace: Hello from France!
[18:27, 8/30/2026] You: Sure, I will take a look
```

To copy whole messages, choose **Select** from a message's menu (or
Ctrl-click a message), then select the other messages
you want. Press `Ctrl+C`. The clipboard includes
only the selected messages, in chat order, using the same sharing format,
even if some have scrolled off-screen. Attachments contribute a text label and
any caption; their files are not copied. Copying keeps the selection open.

On Wayland, copied text stays on the clipboard after the window closes to the
tray, so it can be pasted into other apps while WhatsVoid keeps running in the
background. This needs a desktop that supports clipboard data-control
(Hyprland, wlroots desktops, KDE, sway). Where it is missing, GNOME among them,
the clipboard is only available while the window is open.

## Links

A phone number in a message is a link: clicking it offers to start a chat
with that number or to copy the number as it is written.

WhatsVoid registers the `whatsapp:` and `wa:` schemes, so a link that names a
chat opens that chat here. This works from a terminal, a script, or anything
else that hands a link to the desktop.

```sh
xdg-open 'whatsapp://send?phone=20123456789'
whatsvoid 'https://wa.me/20123456789?text=Invoice%20%23123%20is%20attached'
whatsvoid +20123456789
whatsvoid 'https://chat.whatsapp.com/AbCdEf1234567890XyZ'
```

A number on its own, a `wa.me` or `api.whatsapp.com` link, and the
`whatsapp://send?phone=` URI all name the same chat. A `text=` template, which
most shared links carry, lands in the composer without being sent, so you can
edit it or add to it before sending. The composer keeps whatever you were
already typing, and a chat with unsent text of your own keeps it: a template
never replaces a draft you wrote.

A `chat.whatsapp.com` group invite link given to `whatsvoid` shows the same
invite as clicking it in a message: the group is looked up, and you choose
whether to join.

When WhatsVoid is already running the link brings its window forward on that
chat rather than starting a second copy, and when it is not it starts and
opens the chat. A running copy of an older WhatsVoid that cannot open the link
only brings its window forward, and the command says so: quit it and run the
command again. While the app lock is up links wait for the unlock rather than
opening anything the lock hides, and then open in the order they arrived.

A `https://wa.me/...` link opened in a browser still opens WhatsApp Web: the
desktop decides what a web link means, and a browser cannot be told to hand
one link to another app. Use the `whatsapp:` form, or `whatsvoid`, for that.

An unreadable argument opens nothing and says so, rather than opening a chat
it guessed at.

---

← [Getting started](getting-started.md) · [Docs home](../README.md) · [Stickers, attachments and media](media.md) →
