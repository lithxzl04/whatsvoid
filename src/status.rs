//! WhatsApp Status updates: kept for a day in the account's encrypted archive,
//! apart from chats, and never answered with a receipt by being received.

use crate::model::Content;

/// The chat id updates are posted to, which a reply's quote names.
pub const BROADCAST: &str = "status@broadcast";
/// An update expires 24 hours after it was posted.
pub const LIFETIME: i64 = 24 * 60 * 60;
/// How far ahead of this computer's clock a post time may be. The server
/// stamps updates, so a clock a little slow must not drop fresh ones; a later
/// time cannot stretch an update's life by more than this.
pub const CLOCK_SKEW: i64 = 5 * 60;
/// Updates kept at once. Our own go last, then the oldest.
pub const LIMIT: usize = 1024;
/// Updates kept for one author, so one contact cannot push out everyone else's.
pub const PER_SENDER: usize = 64;
/// Largest protocol message kept for one update: its caption and media keys.
pub const RAW_LIMIT: usize = 256 * 1024;
/// Deletions remembered at once, so a late delivery cannot restore one.
pub const REVOKE_LIMIT: usize = 4096;
/// Deletions remembered for one author, so one contact's deletions cannot
/// push out everyone else's.
pub const REVOKE_PER_SENDER: usize = 128;

/// Largest arrived preview kept for one update; WhatsApp's are a few KB.
pub const THUMBNAIL_LIMIT: usize = 64 * 1024;
/// How long a picture or text update stays on screen before the next.
pub const SHOWN_FOR: f32 = 5.0;

/// Longest text update, as the phone allows.
pub const TEXT_LIMIT: usize = 700;
/// WhatsApp's own cap on a text update's lines.
pub const LINE_LIMIT: usize = 10;

/// Whether an update's text is past WhatsApp's 700 characters or 10 lines.
pub fn too_long(text: &str) -> bool {
    text.chars().count() > TEXT_LIMIT || text.split('\n').count() > LINE_LIMIT
}
/// Longest video update, in seconds; the phone splits longer ones.
pub const VIDEO_SECONDS: u32 = 60;
/// Largest picture or video file a post takes.
pub const MEDIA_LIMIT: u64 = 64 * 1024 * 1024;
/// The backgrounds a text update can have, `0xAARRGGBB`: WhatsApp's green first.
pub const BACKGROUNDS: [u32; 6] = [
    0xFF24_5C4B,
    0xFF1F_4E79,
    0xFF6B_2D82,
    0xFF8C_2F39,
    0xFFB3_5F00,
    0xFF37_474F,
];

/// Who updates go to: one post's choice, or the account's own setting
/// (Settings > Privacy > Status), which new posts start from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudienceMode {
    /// Every saved contact.
    Contacts,
    /// Every saved contact but those selected.
    Except,
    /// Only the saved contacts selected.
    Only,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audience {
    pub mode: AudienceMode,
    /// Canonical contact ids.
    pub selected: std::collections::BTreeSet<String>,
}

impl Audience {
    pub fn new(mode: AudienceMode) -> Self {
        Self {
            mode,
            selected: Default::default(),
        }
    }

    /// Who among `contacts` this audience reaches. A selection can only
    /// narrow the saved contacts, never add someone else.
    pub fn recipients<'a>(&self, contacts: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        contacts
            .into_iter()
            .filter(|id| match self.mode {
                AudienceMode::Contacts => true,
                AudienceMode::Except => !self.selected.contains(*id),
                AudienceMode::Only => self.selected.contains(*id),
            })
            .map(str::to_owned)
            .collect()
    }
}

/// The contacts a post can go to: saved in the address book (a name of our
/// own, not just the one they gave themselves), never us, never someone
/// blocked. Chat history and push names are not an address book.
pub fn saved_contacts<'a>(
    contacts: impl IntoIterator<Item = &'a crate::model::Contact>,
    me: Option<&str>,
    blocked: impl Fn(&str) -> bool,
) -> Vec<&'a crate::model::Contact> {
    let mut saved: Vec<_> = contacts
        .into_iter()
        .filter(|contact| {
            contact
                .full_name
                .as_deref()
                .is_some_and(|name| !name.trim().is_empty())
        })
        .filter(|contact| {
            crate::model::phone_of(&contact.id).is_some() || contact.id.ends_with("@lid")
        })
        .filter(|contact| me != Some(contact.id.as_str()) && !blocked(&contact.id))
        .collect();
    saved.sort_by_key(|contact| contact.display_name().unwrap_or(&contact.id).to_lowercase());
    saved
}

/// A post being written: text alone, or a picture or video with the text
/// as its caption.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub text: String,
    /// A text update's background, from [`BACKGROUNDS`].
    pub background: u32,
    pub media: Option<std::path::PathBuf>,
}

/// A message forwarded to our status: its text, or its downloaded photo or
/// video with the caption. Other kinds of message cannot be.
pub fn forwarded_draft(content: &crate::model::Content) -> Result<Draft, &'static str> {
    use crate::model::Content;
    let draft = |text: &Option<String>, media| Draft {
        text: text.clone().unwrap_or_default(),
        background: BACKGROUNDS[0],
        media,
    };
    match content {
        Content::Text { text, .. } => Ok(draft(&Some(text.clone()), None)),
        Content::Image { caption, media, .. } | Content::Video { caption, media, .. } => {
            match &media.path {
                Some(path) => Ok(draft(caption, Some(path.clone()))),
                None => Err("Download it first"),
            }
        }
        _ => Err("Only text, photos and videos can go to your status"),
    }
}

/// Whether `audience` can be the account's setting: sharing only with
/// nobody is not a choice the phone offers.
pub fn privacy_complete(audience: &Audience) -> bool {
    audience.mode != AudienceMode::Only || !audience.selected.is_empty()
}

/// The account's status privacy while Settings changes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrivacyEdit {
    /// `None` until a choice is made or the account's setting is known.
    pub audience: Option<Audience>,
    pub search: String,
    /// Sent, waiting for WhatsApp to take it.
    pub saving: bool,
}

/// Where the composer stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Write,
    /// Choosing who it goes to, before it is posted.
    Audience,
}

/// The composer in the Status pane.
#[derive(Clone, Debug, PartialEq)]
pub struct Compose {
    pub draft: Draft,
    pub step: Step,
    /// Who it goes to: `None` until chosen, or offered from the phone's own
    /// setting, so nothing is posted to an audience nobody picked.
    pub audience: Option<Audience>,
    /// Filters the contacts listed for Except and Only.
    pub search: String,
    /// Posting, waiting for WhatsApp to take it.
    pub posting: bool,
}

impl Compose {
    pub fn new() -> Self {
        Self {
            draft: Draft {
                text: String::new(),
                background: BACKGROUNDS[0],
                media: None,
            },
            step: Step::Write,
            audience: None,
            search: String::new(),
            posting: false,
        }
    }

    /// Why it cannot go on to choosing its audience yet, if it cannot.
    pub fn unfinished(&self) -> Option<&'static str> {
        let text = self.draft.text.trim();
        if self.draft.media.is_none() && text.is_empty() {
            Some("Write something, or add a photo or video")
        } else if too_long(&self.draft.text) {
            Some("A status can have up to 700 characters and 10 lines")
        } else {
            None
        }
    }
}

impl Default for Compose {
    fn default() -> Self {
        Self::new()
    }
}

/// The update open in the viewer, and how long it has been on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewing {
    pub sender: String,
    pub id: String,
    /// Seconds on screen, counting only while playing and drawn.
    pub shown: f32,
    pub paused: bool,
    /// Whether its video has started playing, so its end can be told from
    /// not having begun.
    pub started: bool,
    /// The order contacts are walked in, fixed when the viewer opened, so
    /// one moving to Viewed as it is watched does not change what comes next.
    pub authors: Vec<String>,
}

impl Viewing {
    pub fn new(sender: &str, id: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            id: id.to_owned(),
            shown: 0.0,
            paused: false,
            started: false,
            authors: Vec::new(),
        }
    }
}

/// Starts the name a Status video plays under in the shared video player,
/// where chat videos play under their message id, which never has a colon.
const VIDEO_KEY: &str = "status:";

/// The name `sender`'s video update `id` plays under.
pub fn video_key(sender: &str, id: &str) -> String {
    format!("{VIDEO_KEY}{sender}:{id}")
}

/// Whether the player's current video is a Status update's.
pub fn is_video_key(message: &str) -> bool {
    message.starts_with(VIDEO_KEY)
}

/// Whether an update posted at `posted_at` may still be shown at `now`.
pub fn alive(posted_at: i64, now: i64) -> bool {
    posted_at <= now.saturating_add(CLOCK_SKEW) && now.saturating_sub(posted_at) < LIFETIME
}

/// One update as the window sees it. Its protocol keys stay in the worker.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    /// The author's canonical id; ours for our own updates.
    pub sender: String,
    /// Whether we posted it, from this computer or another device.
    pub own: bool,
    /// The push name the update arrived with.
    pub name: Option<String>,
    pub timestamp: i64,
    /// Text, image, video or audio; nothing else is kept.
    pub content: Content,
    /// A text update's background, `0xAARRGGBB`.
    pub background: Option<u32>,
    /// The small JPEG a picture or video arrives with, shown until the
    /// media itself is downloaded.
    pub thumbnail: Option<Vec<u8>>,
    /// Whether we have viewed it, here or on another device.
    pub seen: bool,
    /// Who has seen our own update and when, the latest first. Others'
    /// updates have none.
    pub viewers: Vec<(String, i64)>,
}

impl Item {
    pub fn alive(&self, now: i64) -> bool {
        alive(self.timestamp, now)
    }

    /// The picture or video it shows, if it shows one.
    pub fn media(&self) -> Option<&crate::model::Media> {
        match &self.content {
            Content::Image { media, .. } | Content::Video { media, .. } => Some(media),
            _ => None,
        }
    }
}

/// The order contacts' updates are listed and walked in, from `items`
/// newest first: authors with something unseen, then those seen in full,
/// each part by its newest update. Our own are left out.
pub fn walk<'a>(items: impl IntoIterator<Item = &'a Item>) -> Vec<String> {
    let mut authors: Vec<(&str, bool)> = Vec::new();
    for item in items.into_iter().filter(|item| !item.own) {
        match authors
            .iter_mut()
            .find(|(sender, _)| *sender == item.sender)
        {
            Some((_, unseen)) => *unseen |= !item.seen,
            None => authors.push((&item.sender, !item.seen)),
        }
    }
    // Stable: each part keeps its newest-first order.
    authors.sort_by_key(|(_, unseen)| !unseen);
    authors
        .into_iter()
        .map(|(sender, _)| sender.to_owned())
        .collect()
}

/// An update's picture or video, to record a download on.
pub fn media_mut(item: &mut Item) -> Option<&mut crate::model::Media> {
    match &mut item.content {
        Content::Image { media, .. } | Content::Video { media, .. } => Some(media),
        _ => None,
    }
}

/// The picture or video of `sender`'s update `id` among `items`.
pub fn media_of<'a>(
    items: &'a mut [Item],
    sender: &str,
    id: &str,
) -> Option<&'a mut crate::model::Media> {
    items
        .iter_mut()
        .find(|item| item.sender == sender && item.id == id)
        .and_then(media_mut)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_text_update_stops_at_700_characters_or_10_lines() {
        assert!(!super::too_long(&"x".repeat(700)));
        assert!(super::too_long(&"x".repeat(701)));
        assert!(!super::too_long(&["a"; 10].join("\n")));
        assert!(super::too_long(&["a"; 11].join("\n")));
    }

    use super::*;

    #[test]
    fn contacts_with_something_unseen_come_first_each_part_newest_first() {
        let item = |sender: &str, own: bool, seen: bool| Item {
            id: sender.into(),
            sender: sender.into(),
            own,
            name: None,
            timestamp: 0,
            content: Content::Text {
                text: String::new(),
                preview: None,
            },
            background: None,
            thumbnail: None,
            seen,
            viewers: Vec::new(),
        };
        // Newest first, as the archive hands them over.
        let items = [
            item("watched", false, true),
            item("me", true, false),
            item("half", false, true),
            item("new", false, false),
            item("half", false, false),
        ];
        assert_eq!(walk(&items), ["half", "new", "watched"]);
    }

    #[test]
    fn a_post_reaches_saved_contacts_only_and_a_selection_only_narrows_them() {
        let contact = |id: &str, saved: Option<&str>| crate::model::Contact {
            id: id.into(),
            full_name: saved.map(Into::into),
            first_name: None,
            push_name: Some("pushed".into()),
        };
        let all = [
            contact("1@s.whatsapp.net", Some("Ann")),
            contact("2@s.whatsapp.net", None),
            contact("3@s.whatsapp.net", Some(" ")),
            contact("4@s.whatsapp.net", Some("Bob")),
            contact("5@s.whatsapp.net", Some("Me")),
            contact("6@s.whatsapp.net", Some("Blocked")),
            contact("group@g.us", Some("A group")),
        ];
        let saved: Vec<&str> = saved_contacts(&all, Some("5@s.whatsapp.net"), |id| {
            id == "6@s.whatsapp.net"
        })
        .into_iter()
        .map(|contact| contact.id.as_str())
        .collect();
        assert_eq!(saved, ["1@s.whatsapp.net", "4@s.whatsapp.net"]);

        let mut audience = Audience::new(AudienceMode::Contacts);
        assert_eq!(audience.recipients(saved.iter().copied()).len(), 2);
        // A selected stranger is never added.
        audience.selected = ["4@s.whatsapp.net", "9@s.whatsapp.net"]
            .map(String::from)
            .into();
        audience.mode = AudienceMode::Except;
        assert_eq!(
            audience.recipients(saved.iter().copied()),
            ["1@s.whatsapp.net"]
        );
        audience.mode = AudienceMode::Only;
        assert_eq!(
            audience.recipients(saved.iter().copied()),
            ["4@s.whatsapp.net"]
        );
        audience.selected.clear();
        assert!(audience.recipients(saved.iter().copied()).is_empty());
    }

    #[test]
    fn an_update_lives_one_day_from_its_post_and_tolerates_a_slow_clock() {
        assert!(alive(1000, 1000));
        assert!(alive(1000, 1000 + LIFETIME - 1));
        assert!(!alive(1000, 1000 + LIFETIME));
        // This computer is a minute behind the server.
        assert!(alive(1060, 1000));
        assert!(!alive(1000 + CLOCK_SKEW + 1, 1000));
    }
}
