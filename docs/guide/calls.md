# Calls

The phone and camera buttons in a one-to-one chat's header start a voice or a
video call; while that chat has a call, a hang-up button takes their place.
The call screen opens as soon as you press the button and says
**Connecting…** while the call is set up, **Calling…** once it is sent, and
**Ringing…** once the other phone rings, when you also hear a ringback tone.
Hanging up before then cancels the call before it reaches them. An incoming call takes over the
window with the caller's picture and name, and **Accept** and **Decline**. It
also raises a desktop notification and plays a ringtone until it is answered, declined,
or given up, so a window hidden in the tray does not hide the call. If word
that a call ended never arrives (a dropped connection can lose it), a call
still ringing after two minutes is filed as missed, so the next call rings. The
ringtone follows your notification sound: with the sound set to **None**, or
notifications off, a call shows without ringing. A call in a
muted, archived, or locked chat stays as quiet as a message in it. A locked
chat's call waits in a strip at the bottom of the window as "Locked chat" until
you open the locked chats with their code.

During a call the window shows the length of the call, counted from the moment
the two sides are connected, and the controls along the bottom: mute, the
microphone and speaker pickers, and hang up. Mute tells the other side, as on
the phone. The arrow in the top corner puts the call screen aside: the call
keeps running in a strip at the bottom of the window with **Return to the
call** and a hang-up button, and you can read and write in any chat meanwhile.
Escape does the same, and leaves full screen first. Only hanging up ends a
call; closing the window to the tray keeps it running. A call you hang up or
decline leaves the screen at once; one the other side ends, declines, or
misses, or one that could not connect, says so for a second and a half.

In a video call the other side's picture fills the window and yours sits in the
top corner. The camera button turns your camera off and on; in a voice call it
asks the other side to switch to video, and when they ask, the call screen says
so and the same button answers. A computer without a camera, or with one another
program is using, still takes part in a video call: you see the other side, and
your camera stays off.

Your picture follows the connection. A call starts at a moderate quality and
rises to 720p at 25 frames a second while the other side reports a clean
connection; when it reports loss, or receives much less than WhatsVoid sends, or
the connection cannot keep up, WhatsVoid sends a smaller picture rather than one
that freezes. In a one-to-one call some repair data goes with the picture, so
the other side can rebuild a lost packet instead of freezing until the next
full picture; it comes out of the same budget, so the call uses no more of your
connection.

Calls open the system's default microphone and speaker, and the first camera.
The pickers move a call to another device while it runs without changing your
system's defaults; a device that goes away falls back to the default, and the
call screen says so. Cameras come through Video4Linux. The Flatpak is allowed
its devices for this, since Flatpak has no narrower permission for cameras.
YU12 (I420) cameras, including Iriun Webcam, are read natively without an
external converter. Start Iriun on the computer and connect the phone before
selecting its camera in a call.
Calls use the system's own audio (PipeWire, PulseAudio or ALSA). WhatsVoid
cancels echo itself, with the echo canceller
browsers use (WebRTC's), so you can call with speakers and a microphone and the
other side does not hear themselves: what the speaker plays is taken back out of
what the microphone picks up before it is sent, including the room's
reverberation, which in a bare room with desk speakers is most of the echo. The
first moments of a call, or of a new device, may let a little echo through while
it learns the room, and while both of you talk at once your voice may come
through a little quieter in a very reverberant room. It
also turns down steady background noise, such as a fan, and raises a quiet
microphone (by at most the same amount voice messages are raised), but it never
changes your system's microphone volume. With headphones there is no echo to
take out and your voice goes out as it is; there is nothing to switch.

## Group calls

Group calls are experimental. A group's header has the same call buttons as
a person's, a call to one of your groups rings here as any call does, and a
call link in a message (`call.whatsapp.com/voice/…` or `/video/…`) joins that
call. Everyone hears everyone, and each person's video gets a tile of its own.
In testing your own video, as the others see it, still stopped for a moment
every few seconds: one-to-one calls rebuild lost video from repair packets,
and group calls do not yet. If WhatsApp has not turned on group calls from a
computer for your account, starting one says so: ask someone in the group to
call it, and answer here.

One call at a time: a call to another of your numbers while one is up is
declined there. With several numbers linked, a call to a number that is not on
screen still rings, under that number's own names.

Every call takes its place among the chat's messages, as on the phone: who
called, voice or video, how long it lasted, or that it was missed, declined, or
not answered. Calls made here are filed when they end, and so are the phone's:
the ones it reports as they happen, the calls missed while WhatsVoid was closed,
and the call history it sends when the computer is linked. Right-click a call
in a chat to call back from there.

**Calls** in the rail on the left of the chat list (`Ctrl+Shift+2`) opens the
**Calls** tab, laid out as in WhatsApp: the list shows
every call of the number on screen, newest first, with calls in a row from the
same person folded into one row with a count. Each row says which way the call
went (a missed call's name is red), when, and how it went; a group call's row
also says how many people were on it, when the call's own record names who
took part. Its phone or camera button calls back the same way. The search
field finds calls by name or number. The chips under it show **All** calls or
only the **Missed** ones (calls
to you that nobody answered, group calls included); a search looks among the
calls the chip shows, and WhatsVoid remembers the chip for each number. The chat
you had open stays beside the list; clicking a row opens that
person's chat there instead, at the call, with the voice and video buttons in
its header. With no chat open, the pane beside the list offers **Start call**.
The **New call** button in the list's header (or **Start call**) opens a list
of the people you call most often and all your contacts, searchable by name or
number, each with a voice and a video button. Click **Chats** in the rail,
press `Ctrl+Shift+1`, or press Escape to go back to the chats. Switching
numbers keeps the Calls tab open on the other number's calls. In a narrow
window the list takes the whole window beside the rail, and a picked call's
chat opens over both, with a Back button. Group calls show up in the history
under their group, named by who called; they are started on the phone.

---

← [Chats, labels and locked chats](chats.md) · [Docs home](../README.md) · [Status](status.md) →
