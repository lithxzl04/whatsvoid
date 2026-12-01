# Notifications and the tray

Closing the window keeps WhatsVoid linked in the tray, unless **Keep running when
the window closes** is off, which also leaves out the tray icon. Click the tray
icon to reopen the window, and click it again to hide a window that is in front.
Launching the app again reopens the window. To quit, use **Quit** in the tray
menu, or **Quit WhatsVoid** in the launcher's right-click menu (KDE Plasma's
task manager and application menu, GNOME's Dash). `whatsvoid quit` in a terminal
or a script quits the running copy the same way, and does nothing when none runs.
A copy from before this command is left running, and the command says so and fails.
With several numbers linked, a notification's title also names the number it
came to. The tray icon shows how many chats are unread, up to 9+. It is white on a dark
panel and black on a light one, following the desktop's colour scheme (GNOME's
top bar counts as dark). A desktop that does not say keeps the green icon.
Launchers that support the Unity Launcher API show the unread count as a badge
on the app icon: KDE Plasma's taskbar, with **Show badges** enabled in the Task
Manager settings, and GNOME's Dash to Dock or Dash to Panel. The icon and badge
stay with the app when its window is closed and reopened.
Notifications show the chat picture, and a click on a notification opens the
chat at the message it announced. This holds for the 32 most recent tracked
notifications; older notifications remain in system history without a message
click listener. Reading a chat removes its tracked notifications.
A notification that arrives while the window is open behind others also
highlights WhatsVoid in the taskbar until you switch to it. GNOME and Hyprland
get no highlight: GNOME would show a second notice, and Hyprland can bring the
window to the front instead. Muted chats do not send notifications, and
archived chats stay quiet while they remain archived. You can change both settings.
With several numbers linked, turning a mouse wheel over your picture moves to
the next or previous number. The bell beside a number in the account switcher
mutes all of that number's notifications while it stays connected, and leaves
its unread chats out of the app icon's badge, as a muted chat's are.
To keep messages off the screen, turn off **Show message content in
notifications** in Settings: notifications then say only "New message".
To hear less from busy chats, set **Limit repeat notifications** in
**Settings > Notifications** to direct messages, groups, or both: a chat then
sends one notification, then stays quiet for 10 minutes or until you read it,
here or on another device. In a group, a mention of you or a reply to you always notifies.

Press `Ctrl+/` or click the keyboard button under the composer to list all
shortcuts.

---

← [Communities](communities.md) · [Docs home](../README.md) · [Screen readers](accessibility.md) →
