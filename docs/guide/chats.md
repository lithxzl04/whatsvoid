# Chats, labels and locked chats

## Chats

Someone without a saved contact or profile name shows as their phone number. In
a group that hides numbers, WhatsApp sends only a masked one such as
`+233∙∙∙∙∙∙42`, and WhatsVoid shows that until WhatsApp reveals the whole number.

To find a contact in **New chat**, type part of their name or number. Each
word you type matches the start of a word in the name, in order: `will shak`
finds William Shakespeare, and `j d` finds John Doe. A plain part of the name
also works, such as `liam`. The first match is highlighted; press Enter to open
its chat. The list is only as tall as its matches, up to the space the window
leaves.

Connection and history-sync notices appear below the open chat’s header,
leaving the chat list in place. In a narrow window showing only the list,
the notice appears below the list header. Retry and update actions stay
available in the notice.

To message someone without saving their number, open **New chat**, choose
**Add contact**, enter the number with its country code, leave the name blank,
and choose **Message**. A leading `+`, spaces, hyphens and brackets are fine;
anything else, such as an extension, is refused rather than dropped. WhatsVoid
asks WhatsApp whether the number is registered before it opens the chat, and
a failed check can be retried. Add a name instead to save the contact.

To make a group, open **New chat** and choose **New group**. Each contact gets a
check box: search for a name, check the person, and search for the next; the
people you pick appear above the list, and clicking one there takes them off
again. Choose **Next**, type the group's name (WhatsApp allows up to 100
characters), optionally choose **Add group photo** (cropped to a centred
square, as the group details' photo is), and choose **Create**. You are the
group's admin, and the new group opens straight away. Some people's privacy
settings only let certain contacts add them to groups: when WhatsApp does not
add someone, WhatsVoid names them after the group is created, and you can send
them the group's invite link from its details. **Back** steps back, unchecking everyone returns to the
contact list, and Escape closes the dialog.

The search bar finds chats by name, number, or latest message; searches all
messages stored on this computer; and finds contacts without an existing chat.
Names match as they do in **New chat**: each word you type can start a word of
the name, in order, so `will shak` finds William Shakespeare. Use `↑`/`↓` to select a matching chat and Enter to open it ready for typing.
Click a message result to jump to it, or a contact to start a chat. Use
`Alt+↑/↓`, or `Ctrl+Shift+[` and `Ctrl+Shift+]` as in WhatsApp, to switch chats
without leaving the composer, and
`Ctrl+1` through `Ctrl+9` to open the chat at that position in the list. Within an open
chat, `PgUp`/`PgDn` scroll by about a page, and `Home`/`End` (or `Ctrl+End`)
jump to the top or the newest message when the input is empty. With text in
the input, they move the text cursor as in any editor.

With a mouse that has them, the **Back** and **Forward** side buttons step
through the places you have visited, as in a browser: between chats, and
between the chat list, Settings, and the wallpaper picker. Forward repeats a
step until you visit something new. The buttons do nothing while a dialog,
menu, or other overlay is open; close it first, with Escape or its own button.

Sending while reading older messages keeps your place. Use the
newest-message button or `End` to return to the latest message when you are
ready. After you send, the chat moves to the top of the chat list, and the list
follows it there when it was already at or near the top. Scrolled further down,
working through older chats, the list keeps your place.
Under the **Favorites** chip, the list keeps the phone's order and stays in place.

While you scroll through a conversation, the day of the first message on screen
stays at the top of the transcript, and fades away a moment after you stop.

A shared contact message shows the name from its vCard. When the card names a
WhatsApp account, **Chat** opens a private conversation with it and, if the
person is not already in WhatsVoid's contacts, **Add** saves them, adding them to
your phone's contacts if you chose that for the last contact you added. A card with only a local number shows the number.

The contact or group details, opened from the chat header or by right-clicking
a chat in the list, show a chat's disappearing-messages timer, or **Off** once
it has been turned off. Click the timer to choose **Off**, **24 hours**,
**7 days** or **90 days**. Group timers follow the group's settings: when the
group lets members edit its info, any member can change the timer; when only
admins may, only admins can. Members who cannot change it can still see a known
timer. While a timer change is pending, the row is disabled and shows
**Saving…** for both direct chats and groups. Messages you send from WhatsVoid
follow the timer; messages you receive stay in WhatsVoid's archive after they
disappear on your other devices.

To block or unblock a person, open their contact info or either chat menu and
choose **Block contact** or **Unblock contact**, then confirm. Blocking keeps
the conversation and its history; the composer shows an **Unblock contact**
button and keeps your unsent draft. Blocked contacts cannot be sent new direct
messages or called from WhatsVoid. Shared groups are unaffected. Under
**Settings > Privacy > Blocked contacts**, you can also see the account's full
blocked list and unblock people with no chat on this computer.

Changes apply to your WhatsApp account after the server accepts them. WhatsVoid
refreshes the list when connecting, after blocking or unblocking, and when
opening the blocked list. Changes made on your phone
appear at the next refresh, rather than immediately. A failed lookup keeps the
last confirmed list. Blocking requires WhatsApp's phone/privacy-id mapping;
if it is unavailable, try again or block the person on your phone.

The chips under the search bar narrow the list to **Unread**, **Private**
(one-to-one chats), **Favorites** (in your phone's order), or **Groups**.
Followed channels have their own **Channels** chip. **Archived**, in the rail
on the left above **Settings**, opens the archived chats in the list, and
shows how many of them are unread. A chip with unread chats shows how many it
has. Click the active chip again, or **All**, to see every chat. The
filter applies only to this list: search and the archive still show everything.
WhatsVoid remembers the chip or label each account last showed and comes back
to it at the next start.
As on the phone, the list leaves out people you have never exchanged a
message or call with, though your phone sends their chats along with the
others. One stays listed while it is pinned, a favorite, labeled, unread,
locked, open, or holds an unsent draft. Search still finds them, and the
first message or call brings one into the list.
When the chips do not fit the chat list's width, the row fades at its edge:
scroll it with the mouse wheel or a touchpad. The label row scrolls the same
way.

Right-click a chat to pin, favorite, archive, mark as unread, or mute it for
eight hours, one week, or indefinitely. These changes also apply on your
phone. **Clear chat** is in this menu and in the chat header's menu; it needs a
connection and asks first. It clears messages on this computer and your phone,
removes cached media from this computer, and keeps the chat. Media saved in
your configured download folder stays there. **Delete chat** in
the same menu also needs a connection and confirmation. Groups and channels
can be left from the same menu, keeping their history here. `Ctrl+E`
archives the open chat, or unarchives it from **Archived**, as in WhatsApp.
Archiving and unarchiving need a connection. The chat moves only after
WhatsApp accepts the change. If syncing fails, WhatsVoid shows an error and
keeps the last confirmed archive state so you can try again. Failed changes
are not queued.

WhatsVoid follows your phone's **Keep chats archived** (in WhatsApp's chat
settings): with it off, a new message, received or sent, brings an archived
chat back to the list, as on the phone. Until a phone has sent its setting,
**Keep chats archived** in WhatsVoid's Settings decides for that account.
Messages older than the archiving, duplicate deliveries, and history replay
leave archived chats in place.

The search icon in a chat's header (`Ctrl+F`) opens a pane listing that
chat's matches, newest first. Its calendar narrows them to one day.

Click the chat header, or choose **Info** in its menu, to open the info panel
beside the chat. It shows the picture, the number or the members, and the
chat's actions. When WhatsApp lets you edit a group's info, change its description with the
pencil beside it, and rename it with the
pencil beside its name and click its photo to change it. Clicking a
`chat.whatsapp.com` invite link shows the group and joins it without leaving
WhatsVoid.

The details of a group you run (as one of its admins) also let you manage it,
as WhatsApp's own apps do:

- **Invite via link** shows the group's `https://chat.whatsapp.com/` link.
  **Copy link** puts it on the clipboard to paste wherever you like, for
  example to gather friends for a call. **Reset link** asks first, then turns
  the old link off and makes a new one: anyone holding the old link can no
  longer join with it. Anyone with the link can join, so share it only with
  people you would add yourself.
- **Add members** opens the same list as **New group**, without the people
  already in it: check the ones to add and choose **Add**. When someone's
  privacy settings do not let you add them, or they left the group recently,
  WhatsVoid names them; send them the invite link instead.
- **Group permissions** has WhatsApp's switches: whether members (not only
  admins) may edit the group's settings, send messages and add other members,
  and whether admins approve new members before they join. A switch moves
  once WhatsApp accepts the change. Requests to join wait on your phone.
- Each member's row has a **…** menu (also on right-click): **Make group
  admin**, **Dismiss as admin**, and **Remove from group**, which asks first.
  Admins are tagged **Group admin**. The group's creator cannot be dismissed
  or removed.

Members who are not admins see **Add members** and **Invite via link** only
when the group lets every member add people or share its link. WhatsVoid keeps
the link only while the details are open, never on disk.

**Media, links and docs** in the panel lists the photos and videos, the
documents, and the links shared in the chat, newest first: click a photo or a
document to go to its message, or a link to open it in the browser.
The square thumbnails here and along the media viewer's bottom edge show a
centered crop without stretching the picture; opening it shows the full image.
Press Escape to go back to the overview, and again to close the panel. Drag its
edge to change its width. The conversation narrows beside the panel, and when the
window is too tight for the chat list as well, the list steps aside until the
panel closes. In a narrow window the panel is a page of its own: **Back**
returns to the chat. A locked
chat's media is listed only while the locked folder is open.

A person's details also list the groups you are both in, under a heading
such as **3 groups in common**: click one to open it. Groups you left and
locked chats are not listed.

The panel also shows a group's description. You can select and copy its text,
and a long description scrolls. Where WhatsApp lets you edit the group's info,
you can add or change the description there too.

## Locked chats

**Lock chat** in a chat's right-click menu moves it into a locked folder: it
leaves the chat list, search, and the unread count, and never raises a
notification. The lock syncs with your phone and other linked devices.

Choose **Locked** in the rail on the left, above **Settings**, and type your
local code to open
them; the first time, WhatsVoid offers to set one up. The code is separate from
your phone's and adds no encryption beyond the encrypted message archive.
Leaving the tab, changing the code, or closing the window hides them again.

## Labels

Labels are yours alone. They stay on this computer, they never reach your phone,
and nobody else sees them. They are not WhatsApp Business labels, and WhatsVoid
does not read or change those. Open **Labels** in any chat's right-click menu
and choose **Manage labels…** to make one, with a name and one of the offered
colours. WhatsVoid keeps up to twenty.

A chat can wear several labels at once. The **Labels** submenu of a chat's
right-click menu lists them, with a checkmark beside the ones the chat wears;
click one to add or remove it. Deleting a label takes it off every chat and
nothing else; the chats keep their messages.

Once a label exists, a row of label chips appears under the other chips, one
per label, with its colour and the number of unread chats wearing it, followed
by a **+** that opens the label manager. Pick a label to list only the chats
wearing it, channels included. A label is one more chip: picking it lets go of
**Unread** or **Groups**, and picking one of those lets go of the label. Like
the other chips, it does not narrow search or the archive. Click the active
label chip again, or **All**, to see every chat.

A thin rail runs down the left of the chat list: **Chats**, **Status**,
**Calls**, **Communities** and **Channels** (`Ctrl+Shift+1`, `Ctrl+Shift+3`,
`Ctrl+Shift+2`, `Ctrl+Shift+4` and `Ctrl+Shift+5`) at the top;
**Starred**, **Archived** and **Locked** (while you have archived or locked
chats), **Settings**, and your own picture (the account switcher) at the
bottom. **Channels** appears once you follow a channel, and shows the
channels (newsletters) you follow; it is the same list as the **Channels**
filter chip above the chat list. The one on screen is lit. The chat list's header keeps its title, **New
chat**, and the button beside it (`Ctrl+B`), which hides the list: the chats'
avatars then fill the rail between its top and bottom buttons. Unread chats
show their badge, hovering names a chat, clicking opens it, and `Ctrl+B` or
the button under **Calls** brings the full list back.

---

← [Polls and interactive messages](polls-and-interactive-messages.md) · [Docs home](../README.md) · [Calls](calls.md) →
