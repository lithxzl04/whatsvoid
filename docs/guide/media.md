# Stickers, attachments and media

## Stickers

The sticker tab works like WhatsApp's: a row of tabs holds **Recent**
(the clock), **Favorites** (the star), each of your packs, and **+** for
adding more. WhatsVoid adds **Received** (the speech bubble) after Favorites.
Click a WebP sticker to send it; the picker stays open for the next one.
The sticker shows in the chat at once, with the clock, while it uploads.
Animated stickers play on hover.
Lottie (`.was`) stickers received from WhatsApp also play here; sending
and favoriting `.was` require native wire-format support and are not offered.

**Recent** holds the stickers you sent, not the ones you received.
Right-click one to take it out of Recent here and on your phone. A sticker
you sent long ago may be gone from WhatsApp's servers: it joins Recent once
you click it in its chat, which asks your phone for it again.

**Received** holds the stickers people sent you that are already
downloaded, newest first, each once. Stickers already in Recent or
Favorites, and stickers from locked chats, stay out of it.

Right-click a sticker in a chat or the picker to add it to your
**Favorites**. Favorites stay in sync with your phone: a sticker you favorite
or unfavorite on either side follows on the other. A favorite saved long ago,
often one of WhatsApp's own stickers, may be gone from WhatsApp's servers:
WhatsVoid asks for it again a week later, and it appears on the next
connection once a copy reaches this computer, for example when it is sent in
any chat.

Click a downloaded sticker in a chat to see it on its own, larger and playing
if it is animated, with **Add to favorites** or **Remove from favorites** below
it. Click the sticker or outside it, or press Escape, to close it.

Type in the search field to find stickers by emoji (😂), by a word that names
an emoji ("laugh", "duck"), or by pack name. Stickers carry the emojis they
express in their metadata, as WhatsApp's own stickers do.

Under **+**, paste a `signal.art` link from
[signalstickers.org](https://signalstickers.org) (or click **Find packs**), or
open a `.wastickers` file, to import a pack. Signal packs keep each sticker's
emoji. Open a pack's tab and use its delete button to remove it; WhatsVoid asks
first, since that deletes the pack's files. Packs are stored as WebP files on
your computer.

A WhatsApp sticker pack someone shares in a chat shows its name, publisher,
and size. Click **View stickers** to download and look at it, and **Add to my
stickers** to keep it as a pack here. To share one of your packs, open its tab
and click the send arrow beside its name: it goes to the open chat as a
WhatsApp sticker pack of up to 60 stickers, with each sticker's emojis.

You can also make packs of your own: type a name under **Make your own** and
click **Create pack**. Right-click any sticker and choose one of your packs in
the menu to add it; a check mark shows the packs it is already in, and
choosing a checked one takes it back out. A pack keeps its own copy of each
sticker, named by the sticker's content, so the same picture is added once
however many chats it came from. Deleting a pack removes its copies and leaves
your favorites and other packs alone.

To make a sticker from a picture, click **Make a sticker from a picture…**
under **+** and choose a PNG, JPEG, WebP, or GIF. Drag the square to choose
the part you want and use **Size** to resize it. A picture with a transparent
background keeps it unless you turn that off, and then the background becomes
white. Type the emojis that describe it, for search here and for WhatsApp's
sticker suggestions, then **Send** it to the open chat or **Add to favorites**.
The sticker is a 512 × 512 WebP under WhatsApp's 100 KB limit.

## Attachments

Paste a picture or copied files, drop files on the window, or select them with
the paperclip.
On Wayland, attachment paste uses the window's native clipboard, including
inside Flatpak without an X11 connection.
A pasted or dropped attachment is ready at once, so the send key sends it even
when pressed straight after pasting, and a quick Ctrl+V tap pastes a picture
just as a held one does. Other text fields, such as search, paste only text,
and nothing is staged while a menu, the picker, a recording, or a full-size
video is open.
Staged files open a review area below the chat header. The selected photo
is shown large and fitted whole; other files show their name and size. Click
a tile along the bottom to review another file, or **+** to add more. The
normal composer stays below the preview for your caption, emoji and mentions;
Send is at the right of the file strip. Enter still follows your send-key
setting. To reply with an attachment, start a reply and then attach the file.
When sending several files, the caption and reply quote belong to the first
one. Hover a tile to remove that file. Escape or the review area's close button
discards all staged files, the caption and its reply quote.

With exactly one supported photo (JPEG, PNG, or WebP) staged, select
the **View once** icon (a 1 inside a dashed circle) beside the caption. It lights
up when enabled, and sends the photo as a WhatsApp view-once message. You can still
add a caption. The sent message appears as a view-once placeholder in WhatsVoid;
the recipient opens it on their phone. You can reply to a view-once message
like any other. This option is not available for
documents or batches of attachments.
If you add more attachments, or a refused send returns to a draft with other
attachments, remove the extras or turn off **View once** before sending.
WhatsVoid keeps this choice until you switch it off, send, or clear the draft.

Pictures sent this way become photos, which WhatsApp shows inline but
compresses: transparency and the file's metadata are lost. To send a picture as
it is, choose **Send as document** in the plus menu beside the message field
instead. The files you select there go as documents with their own name and
bytes, pictures included, and show as files in the review area until you send
them.

Videos go as playable video messages only when they are MP4. WhatsApp does
not deliver a video message in another format, and WhatsVoid does not convert
videos, so a QuickTime `.mov`, WebM, MKV, or AVI file goes as a document
instead and arrives as the original file. Audio works the same way: MP3, M4A,
AAC, AMR, and OGG go as audio messages, other formats as documents.

Staged attachments stay with their chat, along with their caption and reply,
when you switch chats or accounts, and come back when you return. Unlike text
drafts, they are kept only while WhatsVoid runs. A refused attachment send goes
back to the chat it was meant for.

Pinned chats stay first. Other chats with unsent text or attachments appear
below the pins once you leave their conversation. Opening a draft, typing,
or clearing it keeps its draft priority until you leave again. Within each
group, chats keep their usual latest-message order. The Favorites chip keeps
the phone's favorites order below pins.

While a file or pasted picture goes out, a strip above the composer names it
and shows how much has been sent and, after the first second, about how long
the rest takes; it leaves when the file has gone, or if the send fails. Its
close button cancels the send, and nothing reaches the chat.

Select a picture in the review area and click **Edit picture** to draw on it,
crop it or turn it before sending. The picture opens over the window with the
tools along the top: **Crop**, **Pen**, **Highlighter**, **Arrow**,
**Rectangle**, **Pixelate** and **Text**. The first time the editor opens, the pen is
picked, so a drag across the picture draws a line. The pen, highlighter, arrow
and rectangle draw in one of seven colours and three thicknesses, picked under
the picture. Until WhatsVoid quits, the editor opens with the tool, colour and
thickness you used last. **Pixelate** turns the
region you drag over into coarse blocks, to hide a name or a number. The
blocks show in the colours the sent picture will have; a large picture shows
them in a plain colour for a moment while WhatsVoid reads it. **Undo**
and **Redo** step through the marks, also with Ctrl+Z and Ctrl+Shift+Z or
Ctrl+Y.

With **Text** picked, click the picture and type. Enter keeps the text and
Shift+Enter starts a new line; Escape drops what you typed. Click a text to
type into it again, or drag it to move it; a text you empty goes away. The
text takes the colour picked under the picture, one of three sizes, and
**Text background** puts a box in that colour behind it, with white or black
letters. Each text added, typed over or moved is one step for **Undo**. Text
is drawn in Inter, so letters Inter does not have, such as emoji, are left
out, and right-to-left and other scripts that need shaping do not come out
right yet. Turning the picture turns its text with it; typing into a turned
text sets it upright again.

With **Crop** picked, the region to keep is marked, and you can drag it by its
edges and corners or move it whole. **Turn left** and **Turn right** turn the
picture a quarter at a time, marks included, and **Reset** puts it back the way
it started, without marks. Press Enter or click the check to keep the changes,
or Escape or the close button to leave the picture as it was. If the changes
cannot be saved, WhatsVoid says why. Unless the editor is already busy with
another picture, it also opens again with them, so you can try once more
without redrawing them. Opened from the keyboard, the editor puts focus on the check (**Keep changes**), Tab moves
between its buttons, and Enter or Space presses the focused one, so Enter on
the close button cancels. Drawing and the crop region work with the pointer
only.

Keeping the changes does not change the file you picked. WhatsVoid draws the
marks, writes the result beside its other media and sends that one, keeping
any see-through parts of it. Opening the editor again starts from your
original with the marks and the crop you chose, so you can still undo a mark or
widen the crop back out without a second pass over the picture.

To send a photo from your camera, click the camera beside the microphone (it
shows while the message field is empty). The camera opens over the window; click
the round button or press Enter to take the photo, or press Escape or the close
button to leave without one. The camera shows you as a mirror does, but the
photo is saved the right way round, so writing in it reads correctly, as on a
phone. The photo goes to the review area and the picture
editor opens on it, so you can draw or type on it, crop or turn it, then add a
caption and send it as any other picture. WhatsVoid uses the first camera it finds, and the camera turns off
once the photo is taken, the camera is closed, or you leave the chat.

Pictures and videos sent as a WhatsApp album appear together in a grid, and so
do four or more photos in a row from one person on one day, without captions.
Otherwise only
items with the same protocol album identity, sender and local calendar date
are grouped. A reply shared by several items appears once above the grid;
different reply targets keep their own previews. If only some items carry
the quoted text, the preview uses one of those copies.
With automatic downloads on, each item up to 64 MiB downloads as it comes
into view, as a single attachment does.
**Download all** downloads every item that is not on this
computer yet, whatever its size, as clicking each one would, and shows
individual failures; **Save all…** copies downloaded files to a folder
without replacing existing files. Open an item to view it individually, and
right-click it to reply to, react to, forward or delete that item alone. A
download that fails marks only its own item; click it to retry.

Incoming attachments up to 64 MiB download when they enter view if automatic
downloads are on, or on click. Visible stickers download automatically even
when that setting is off. Larger attachments never download on their own:
click one, or choose **Download** in its right-click menu, and it downloads
whatever its size. While it downloads, the ring over it fills as the file
arrives. A download may take longer the larger the file is, at
least two minutes plus one second for every 128 KiB, before it gives up and
offers a retry. If an attachment has expired, WhatsVoid asks your phone to upload
it again. A live-location share shows the position this linked device received;
WhatsApp sends later positions only to the phone. WhatsVoid marks when newer
positions are available there, but cannot follow the moving location here.

## Locations

**Send location** in the plus menu beside the message field opens a dialog that
takes a spot as text: a pair of coordinates such as `-23.5505, -46.6333`, or a
link to a spot on Google Maps, Apple Maps, OpenStreetMap, or a `geo:` URI.
Coordinates may be separated by a comma or a space, and written with a dot or a
comma as the decimal mark. The dialog shows the spot and a link to it before
anything is sent, and refuses text it cannot read instead of guessing a place.

WhatsVoid reads the text on this computer and fetches nothing: no map, no place
name, and no address. Links to other sites are not read, even when they carry
coordinates. Short links such as `maps.app.goo.gl` only say where they lead when
opened online, so the dialog asks for the full link or the coordinates instead;
open the short link in your browser and copy the address it ends up at.

What goes out is a location that stays where it was sent. A position that keeps
moving is shared from the phone only, so a linked device such as WhatsVoid sends
the spot. It has no place name or address, since WhatsVoid does not look one up.
If the location cannot be sent, the dialog comes back with the spot in it; if
you have moved to another chat or opened something else since, the coordinates
wait in that chat's message field instead.

A location shows in a chat as a card with the place name and address when the
sender's phone sent them (otherwise its coordinates), and a link that opens in
your browser's map.

## Videos and photos

Click a video to download it to the local cache and play it in its message,
with sound, a seek bar, a speed chip, and a mute switch; round video messages
play inside their circle. Click the speed chip to cycle 1x, 1.5x, and 2x, as on
voice messages: voices keep their pitch, stereo sound stays stereo, and the
speed stays for the next video until WhatsVoid quits. Already downloaded videos
play from their local file. Playback
waits for the download to finish; videos over the
[64 MiB automatic download limit](#attachments) download when you click them.
Double-click one, or use the button at the end of its
controls, to play it in the full-window viewer:
Space plays and pauses, the arrows jump five seconds, M mutes, S changes the
speed, and Escape closes the viewer and stops the video. The built-in player
plays H.264 video in MP4 files itself, and other video codecs, such as the
HEVC phones often record in, through `ffmpeg` when it is installed (the Nix
package includes it); without it, those open in your system player.

Click a downloaded JPEG, PNG, or WebP photo to open it in the full-window
viewer, with zoom (wheel, Ctrl+wheel, or a pinch, and a double-click between
fitting the window and the original size) and **Copy image**. **Open in the
viewer** in a photo's or a video's menu does the same. The chat's photos,
videos and interactive-card images run along the bottom: click one, press the
Left and Right arrow keys, or hover over the viewer and click the previous and
next arrows at the window’s edges to move between them. Downloaded photos and
videos get a small local preview when the message did not include a thumbnail.
Very large sources may keep a placeholder in the strip to limit memory use. The
header replies, reacts,
forwards, saves or downloads, and shows the message in the chat. A click on the
empty space around the picture, or Escape, closes the viewer. It also closes
when its chat is removed, becomes locked outside the unlocked folder, or when
you close the locked folder. **Save as…** in a downloaded attachment's
right-click menu keeps a copy wherever you choose.

A motion photo has a play button in its corner. Click it to download the short
clip to the local cache and play it over the photo, muted and in a loop; click
again to return to the photo. In the viewer, the play button in the header
plays the clip over the photo with sound, and the photo button beside it goes
back. Clips over 64 MiB are not downloaded.

An audio sticker has a speaker in its corner. Click it to download the
sticker's sound to the local cache and play it; click again to stop it.
Forwarding one keeps its sound, and so does sending one from the picker's
Recent or Received shelf, where it shows the same speaker. A sticker
from your phone's recents or your favorites sends as a picture only, since
WhatsApp does not sync their sound.

## Voice messages

Voice messages play in the chat with a seekable waveform; audio files show a
music icon and a seek bar instead. Pausing releases the sound output so it can
sleep; playing again resumes from the same position. The chip beside the waveform or seek bar
cycles the playback speed between 1x, 1.5x, and 2x. Right-click the
message for every speed, including 1.25x and 1.75x. The choice is remembered
for later messages. To give one chat its own speed, right-click the chat in the
list and pick **Voice message speed**. That chat then always plays at its own
speed, and the chip there changes only that chat. Pick **Default** to follow
the speed of the other chats again. A voice message keeps playing when you
open another chat, with a bar under the header there to pause it, stop it, or
go back to it. When a voice message ends, playback carries on through the
voice messages right after it that you have not heard yet, as on the phone;
any other message ends the run. The speaker's pitch stays the same at every
speed. The first play sends
a played receipt, so your phone marks the voice message as heard. With read
receipts off in your account privacy, the receipt goes only to your own
devices and the sender is not told. With **Send read receipts** off in
WhatsVoid's settings, no played receipt is sent. A voice message you have not
heard yet shows a dot beside its length; it goes away once you play it here or
on another device. When the composer is empty, the send button becomes a
microphone. The light beside the time turns red, and the time starts, once the
microphone delivers sound: one the system had put to sleep can take a moment to
wake, and anything said before then is not recorded. Press Enter or the send
button to send the recording, or Escape or
the delete button to discard it. WhatsVoid raises the volume of quiet recordings.
Starting a reply before recording includes the quoted message.
When someone else records a voice message, a microphone replaces the typing dots.

---

← [Messages](messages.md) · [Docs home](../README.md) · [Polls and interactive messages](polls-and-interactive-messages.md) →
