//! Status updates: filed apart from chats, and answered with a receipt only
//! when opened.
//!
//! The archive holds the only copy. What reaches the window is read back from
//! it, so expiry, deletions and identity changes each happen in one place.
//! Receiving or downloading an update sends nothing; opening one sends its
//! author a read receipt, as WhatsApp does, when our account allows them.
//! Receipts that name `status@broadcast` are kept off the chat paths.

use super::*;
use crate::archive::StatusRecord;
use crate::backend::StatusPost;
use crate::status::{Audience, AudienceMode, CLOCK_SKEW, Draft, Item, LIFETIME};

/// One update as it arrived, live or from history.
struct Arrived<'a> {
    sender: String,
    id: &'a str,
    posted_at: i64,
    own: bool,
    name: Option<String>,
    raw: &'a wa::Message,
}

impl Worker {
    /// Files a live update, or the deletion of one.
    pub(super) fn ingest_status(&mut self, raw: &wa::Message, info: &MessageInfo) {
        let Some((sender, own)) =
            self.status_author(info.source.is_from_me, Some(&info.source.sender))
        else {
            return;
        };
        self.file_statuses([Arrived {
            sender,
            id: &info.id,
            posted_at: info.timestamp.as_secs(),
            own,
            name: (!info.push_name.is_empty()).then(|| info.push_name.to_string()),
            raw,
        }]);
    }

    /// Files the updates a history chunk carried, the phone's own included.
    pub(super) fn ingest_status_history(&mut self, updates: &[wa::WebMessageInfo]) {
        let arrived: Vec<_> = updates
            .iter()
            .filter_map(|update| {
                let key = update.key.as_option()?;
                if key.remote_jid.as_deref() != Some(STATUS_BROADCAST) {
                    return None;
                }
                let author = key
                    .participant
                    .as_deref()
                    .or(update.participant.as_deref())
                    .and_then(Self::jid_of);
                let (sender, own) =
                    self.status_author(key.from_me.unwrap_or(false), author.as_ref())?;
                Some(Arrived {
                    sender,
                    id: key.id.as_deref()?,
                    posted_at: i64::try_from(update.message_timestamp?).ok()?,
                    own,
                    name: update.push_name.clone().filter(|name| !name.is_empty()),
                    raw: update.message.as_option()?,
                })
            })
            .collect();
        if !arrived.is_empty() {
            self.file_statuses(arrived);
        }
    }

    /// Who posted an update: our own id when we did, else the author's
    /// canonical id. `None` when neither is known yet.
    fn status_author(&self, from_me: bool, author: Option<&Jid>) -> Option<(String, bool)> {
        let author = author
            .filter(|jid| jid.is_pn() || jid.is_lid())
            .map(|jid| self.canonical(jid));
        if from_me || author.as_deref().is_some_and(|id| self.is_me(id)) {
            // Never the placeholder `me()` falls back to: the update would
            // stay filed under it once our identity is known.
            let me = self.me_pn.clone().or_else(|| self.me_lid.clone())?;
            return Some((me, true));
        }
        author.map(|id| (id, false))
    }

    fn file_statuses<'a>(&mut self, arrived: impl IntoIterator<Item = Arrived<'a>>) {
        let now = crate::util::now();
        let mut revoked = false;
        let mut records = Vec::new();
        for update in arrived {
            if let Some(id) = revoked_id(update.raw) {
                // Scoped to its author: nobody can delete someone else's update.
                // Kept for as long as a late copy of it could still be shown.
                let until = now.saturating_add(LIFETIME + CLOCK_SKEW);
                match self.archive.revoke_status(&update.sender, id, until) {
                    Ok(removed) => revoked |= removed,
                    Err(error) => log::warn!("could not keep a status deletion: {error}"),
                }
            } else if !update.id.is_empty() && shown(update.raw).is_some() {
                records.push(StatusRecord {
                    sender: update.sender,
                    id: update.id.to_owned(),
                    posted_at: update.posted_at,
                    own: update.own,
                    name: update.name,
                    raw: update.raw.encode_to_vec(),
                    seen: false,
                });
            }
        }
        if revoked {
            self.prune_status_media();
        }
        let mut changed = revoked;
        // After the deletions, which the archive then refuses to re-add.
        match self.archive.add_statuses(&records, now) {
            Ok(added) => changed |= added > 0,
            Err(error) => log::warn!("could not save status updates: {error}"),
        }
        if changed {
            self.emit_statuses();
        }
    }

    /// Sends the window every live update, read back from the archive, with
    /// the picture or video already downloaded where it has been.
    pub(super) fn emit_statuses(&self) {
        let dir = self.status_media_dir();
        let viewers = self.archive.status_viewers().unwrap_or_else(|error| {
            log::warn!("could not read status viewers: {error}");
            Vec::new()
        });
        match self.archive.statuses(crate::util::now()) {
            Ok(records) => self.emit(Event::Statuses(
                records
                    .into_iter()
                    .filter_map(|record| status_item(record, &dir))
                    .map(|mut item| {
                        if item.own {
                            item.viewers = viewers
                                .iter()
                                .filter(|(id, _, _)| *id == item.id)
                                .map(|(_, viewer, at)| (viewer.clone(), *at))
                                .collect();
                        }
                        item
                    })
                    .collect(),
            )),
            Err(error) => log::warn!("could not read status updates: {error}"),
        }
    }

    /// Drops expired updates, on the worker's tick.
    pub(super) fn expire_statuses(&self) {
        match self.archive.expire_statuses(crate::util::now()) {
            Ok(0) => {}
            Ok(_) => {
                self.prune_status_media();
                self.emit_statuses();
            }
            Err(error) => log::warn!("could not expire status updates: {error}"),
        }
    }

    /// Files a contact's updates under their phone number once their privacy
    /// id is known to be them.
    pub(super) fn remap_statuses(&self, from: &str, to: &str) {
        match self.archive.remap_status_identity(from, to) {
            Ok(true) => {
                self.prune_status_media();
                self.emit_statuses();
                self.emit_status_mutes();
            }
            Ok(false) => {}
            Err(error) => log::warn!("could not move status updates: {error}"),
        }
    }

    /// Records that `sender`'s update `id` was opened here and, the first
    /// time, sends its author the read receipt WhatsApp sends: only once our
    /// account is known to allow read receipts, so with them off, or while
    /// that is unknown, nobody is told.
    pub(super) fn see_status(&mut self, sender: String, id: String) {
        match self.archive.see_status(Some(&sender), &id) {
            Ok(true) => self.emit_statuses(),
            // Ours, gone, or seen before: nothing to tell anyone.
            Ok(false) => return,
            Err(error) => {
                log::warn!("could not keep a status view: {error}");
                return;
            }
        }
        let (Some(client), Some(author)) = (self.client.clone(), Self::jid_of(&sender)) else {
            return;
        };
        let commands = self.commands.clone();
        tokio::spawn(async move {
            if !receipts_allowed(&client, &author, &commands).await {
                return;
            }
            if let Err(error) = client
                .mark_as_read(&Jid::status_broadcast(), Some(&author), &[id.as_str()])
                .await
            {
                log::debug!("status read receipt not sent: {error}");
            }
        });
    }

    /// A receipt naming `status@broadcast`: our own view on another device
    /// marks the update seen here, and someone else's view of one of ours
    /// is who has seen it.
    pub(super) fn status_receipt(&mut self, receipt: &wa_events::Receipt) {
        if matches!(receipt.r#type, ReceiptType::Read | ReceiptType::Played) {
            let sender = &receipt.source.sender;
            let viewer = (sender.is_pn() || sender.is_lid()).then(|| self.canonical(sender));
            let Some(viewer) = viewer.filter(|viewer| !self.is_me(viewer)) else {
                return;
            };
            let at = receipt.timestamp.as_secs();
            let mut changed = false;
            for id in &receipt.message_ids {
                match self.archive.add_status_viewer(id.as_str(), &viewer, at) {
                    Ok(added) => changed |= added,
                    Err(error) => log::warn!("could not keep a status viewer: {error}"),
                }
            }
            if changed {
                self.emit_statuses();
            }
            return;
        }
        if !matches!(
            receipt.r#type,
            ReceiptType::ReadSelf | ReceiptType::PlayedSelf
        ) {
            return;
        }
        // The post's author, when the receipt names one.
        let author = receipt
            .source
            .recipient
            .as_ref()
            .filter(|jid| jid.is_pn() || jid.is_lid())
            .map(|jid| self.canonical(jid));
        let mut changed = false;
        for id in &receipt.message_ids {
            match self.archive.see_status(author.as_deref(), id.as_str()) {
                Ok(seen) => changed |= seen,
                Err(error) => log::warn!("could not keep a status view: {error}"),
            }
        }
        if changed {
            self.emit_statuses();
        }
    }

    /// Where Status pictures and videos are kept, apart from chats' media.
    fn status_media_dir(&self) -> PathBuf {
        self.dirs.media_cache_dir().join("status")
    }

    /// Fetches an update's picture or video, verified and under the
    /// automatic size limit, unless it is already here.
    pub(super) fn download_status(&mut self, sender: String, id: String) {
        let dir = self.status_media_dir();
        let message = self
            .archive
            .status_raw(&sender, &id)
            .ok()
            .flatten()
            .and_then(|raw| wa::Message::decode_from_slice(&raw).ok());
        let Some((media, mime)) = message.as_ref().and_then(status_media) else {
            self.emit(Event::StatusMedia {
                sender,
                id,
                result: Err("This update has nothing to download".to_owned()),
            });
            return;
        };
        let path = media_path(&dir, &sender, &id, &mime, None);
        if path.is_file() {
            self.emit(Event::StatusMedia {
                sender,
                id,
                result: Ok(path),
            });
            return;
        }
        let Some(client) = self.client.clone() else {
            self.emit(Event::StatusMedia {
                sender,
                id,
                result: Err("Not connected to WhatsApp".to_owned()),
            });
            return;
        };
        let deadline = attachment_deadline(media.file_length());
        let commands = self.commands.clone();
        tokio::spawn(async move {
            let result = with_attachment_deadline(
                deadline,
                download_attachment(&client, &*media, &dir, &path, ATTACHMENT_DOWNLOAD_LIMIT),
            )
            .await;
            let _ = commands.send(Command::StatusDownloaded { sender, id, result });
        });
    }

    /// Hands a finished download to the window, unless its update went
    /// meanwhile (expired or deleted): then the file goes too.
    pub(super) fn status_downloaded(
        &mut self,
        sender: String,
        id: String,
        result: Result<PathBuf, String>,
    ) {
        let kept = self
            .archive
            .status_raw(&sender, &id)
            .ok()
            .flatten()
            .is_some();
        let result = match result {
            Ok(path) if !kept => {
                let _ = std::fs::remove_file(&path);
                Err("This update is no longer available".to_owned())
            }
            result => result,
        };
        self.emit(Event::StatusMedia { sender, id, result });
    }

    /// Deletes every downloaded picture and video whose update is gone, so
    /// none outlives its day or its author's deletion.
    pub(super) fn prune_status_media(&self) {
        let dir = self.status_media_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        let Ok(keys) = self.archive.status_keys() else {
            return;
        };
        let live: HashSet<String> = keys
            .iter()
            .map(|(sender, id)| status_stem(sender, id))
            .collect();
        for entry in entries.flatten() {
            let path = entry.path();
            let stem = path.file_stem().and_then(|stem| stem.to_str());
            // A download still being staged has no stem of a kept update either,
            // and is cleaned up by its own download if it fails.
            if stem.is_some_and(|stem| !live.contains(stem) && !stem.starts_with('.'))
                && path.is_file()
                && let Err(error) = std::fs::remove_file(&path)
            {
                log::warn!("could not delete an expired status file: {error}");
            }
        }
    }

    /// Hands the window the account's own status audience, the choice a new
    /// post starts from. Close friends and custom lists are not offered: such
    /// a post's audience is chosen from nothing.
    pub(super) fn load_status_audience(&self) {
        use wa::sync_action_value::status_privacy_action::StatusDistributionMode as Mode;
        if let Some(written) = &self.status_privacy_written {
            self.emit(Event::StatusAudience(Some(written.clone())));
            return;
        }
        let audience = self
            .client
            .as_ref()
            .and_then(|client| client.status().audience())
            .and_then(|action| {
                let mode = match action.mode.as_ref()?.as_known()? {
                    Mode::CONTACTS => AudienceMode::Contacts,
                    Mode::DENY_LIST => AudienceMode::Except,
                    Mode::ALLOW_LIST => AudienceMode::Only,
                    _ => return None,
                };
                let selected = action
                    .user_jid
                    .iter()
                    .filter_map(|id| Self::jid_of(id))
                    .filter(|jid| jid.is_pn() || jid.is_lid())
                    .map(|jid| self.canonical(&jid))
                    .collect();
                Some(Audience { mode, selected })
            });
        self.emit(Event::StatusAudience(audience));
    }

    /// Asks for the photo or video of a post.
    pub(super) fn pick_status_media(&self) {
        let events = self.events.clone();
        let waker = self.waker.clone();
        tokio::task::spawn_blocking(move || {
            let Some(path) = rfd::FileDialog::new()
                .set_title("Add to your status")
                .add_filter("Photos and videos", &["jpg", "jpeg", "png", "webp", "mp4"])
                .pick_file()
            else {
                return;
            };
            let _ = events.send(Event::StatusMediaPicked(path));
            waker.wake();
        });
    }

    /// Posts a Status update to the saved contacts `audience` picks. Nothing
    /// goes out while the blocklist is unknown, since a blocked contact
    /// would be among them, nor to an empty audience.
    pub(super) async fn publish_status(&mut self, draft: Draft, audience: Audience) {
        let fail = |worker: &Self, text: &str| {
            worker.emit(Event::StatusPublished(Err(text.to_owned())));
        };
        if self.status_posting {
            return fail(self, "A status is already being posted");
        }
        if !self.privacy_ready || self.blocklist.ids.is_none() {
            return fail(
                self,
                "Wait for your contacts to finish loading before posting",
            );
        }
        if crate::status::too_long(&draft.text) {
            return fail(self, "A status can have up to 700 characters and 10 lines");
        }
        if draft.media.is_none() && draft.text.trim().is_empty() {
            return fail(self, "Write something, or add a photo or video");
        }
        let audience = self.resolve_privacy_ids(audience).await;
        let recipients = self.status_recipients(&audience);
        if recipients.is_empty() {
            return fail(self, "Choose at least one saved contact");
        }
        let Some(client) = self.client.clone() else {
            return fail(self, "Connect to WhatsApp to post");
        };
        let Some(me) = self.me_pn.clone().or_else(|| self.me_lid.clone()) else {
            return fail(self, "Connect to WhatsApp to post");
        };
        let privacy = match audience.mode {
            AudienceMode::Contacts => whatsapp_rust::StatusPrivacySetting::Contacts,
            AudienceMode::Except => whatsapp_rust::StatusPrivacySetting::DenyList,
            AudienceMode::Only => whatsapp_rust::StatusPrivacySetting::AllowList,
        };
        self.status_posting = true;
        let dir = self.status_media_dir();
        let commands = self.commands.clone();
        tokio::spawn(async move {
            let result = publish(&client, draft, &recipients, privacy, &dir, &me).await;
            let _ = commands.send(Command::StatusPublished(result));
        });
    }

    /// Blocked people and exceptions still named by privacy id, matched to
    /// phone numbers through the library's mappings too: a privacy id never
    /// equals the number its contact is saved under. A blocked one that
    /// matches moves to its number in the blocklist itself (`learn_lid`).
    async fn resolve_privacy_ids(&mut self, mut audience: Audience) -> Audience {
        let blocked: Vec<Jid> = self
            .blocklist
            .ids
            .iter()
            .flatten()
            .filter(|id| id.ends_with("@lid"))
            .filter_map(|id| Self::jid_of(id))
            .collect();
        for jid in blocked {
            self.canonical_sync_chat(&jid).await;
        }
        if audience.mode != AudienceMode::Except {
            return audience;
        }
        let mut selected = std::collections::BTreeSet::new();
        for id in std::mem::take(&mut audience.selected) {
            selected.insert(match Self::jid_of(&id) {
                Some(jid) => self.canonical_sync_chat(&jid).await,
                None => id,
            });
        }
        audience.selected = selected;
        audience
    }

    /// The people `audience` reaches among the saved contacts, by the ids
    /// they are filed under. With exceptions, a contact known only by
    /// privacy id is left out: it could be one of the people excepted. So is
    /// a contact saved under a number whose privacy id is unknown, while an
    /// exception or a blocked person is still known only by privacy id: it
    /// could be that person.
    fn status_recipients(&self, audience: &Audience) -> Vec<Jid> {
        let canonical = |id: &str| Self::jid_of(id).map(|jid| self.canonical(&jid));
        let audience = Audience {
            mode: audience.mode,
            selected: audience
                .selected
                .iter()
                .filter_map(|id| canonical(id))
                .collect(),
        };
        let unmatched = (audience.mode == AudienceMode::Except
            && audience.selected.iter().any(|id| id.ends_with("@lid")))
            || self
                .blocklist
                .ids
                .iter()
                .flatten()
                .any(|id| id.ends_with("@lid"));
        let mapped: HashSet<String> = if unmatched {
            self.lid_to_pn
                .values()
                .map(|pn| format!("{pn}@s.whatsapp.net"))
                .collect()
        } else {
            HashSet::new()
        };
        let me = self.me_pn.as_deref().or(self.me_lid.as_deref());
        let saved: std::collections::BTreeSet<String> =
            crate::status::saved_contacts(self.contacts.values(), me, |id| {
                self.blocklist.contains(id)
            })
            .into_iter()
            .filter_map(|contact| canonical(&contact.id))
            .filter(|id| !self.is_me(id) && !self.blocklist.contains(id))
            .filter(|id| audience.mode != AudienceMode::Except || !id.ends_with("@lid"))
            .filter(|id| !unmatched || mapped.contains(id))
            .collect();
        audience
            .recipients(saved.iter().map(String::as_str))
            .iter()
            .filter_map(|id| Self::jid_of(id))
            .collect()
    }

    /// Files a post WhatsApp took as ours, with who it went to.
    pub(super) fn status_published(&mut self, result: Result<StatusPost, String>) {
        self.status_posting = false;
        let post = match result {
            Ok(post) => post,
            Err(error) => {
                self.emit(Event::StatusPublished(Err(error)));
                return;
            }
        };
        if let Some(me) = self.me_pn.clone().or_else(|| self.me_lid.clone()) {
            let record = StatusRecord {
                sender: me,
                id: post.id.clone(),
                posted_at: post.posted_at,
                own: true,
                name: None,
                raw: post.raw,
                seen: false,
            };
            // The update first: the archive forgets audiences of posts it lacks.
            if let Err(error) = self
                .archive
                .add_statuses(&[record], crate::util::now())
                .and_then(|_| {
                    self.archive
                        .keep_status_audience(&post.id, &post.recipients)
                })
            {
                log::warn!("could not keep a posted status: {error}");
            }
            self.emit_statuses();
        }
        self.emit(Event::StatusPublished(Ok(())));
    }

    /// Deletes our post `id` for the people it went to. A post made on
    /// another device has no audience here, so it is deleted there.
    pub(super) fn delete_status(&mut self, id: String) {
        let fail = |worker: &Self, text: &str| worker.emit(Event::Error(text.to_owned()));
        let recipients = match self.archive.status_audience(&id) {
            Ok(Some(recipients)) => recipients,
            Ok(None) => {
                return fail(
                    self,
                    "This update was posted from another device. Delete it there",
                );
            }
            Err(error) => {
                log::warn!("could not read a status audience: {error}");
                return fail(self, "Could not delete this update");
            }
        };
        let recipients: Vec<Jid> = recipients
            .iter()
            .filter_map(|id| Self::jid_of(id))
            .collect();
        let Some(client) = self.client.clone() else {
            return fail(self, "Connect to WhatsApp to delete it");
        };
        let Ok(target) = whatsapp_rust::MessageId::new(&id) else {
            return fail(self, "Could not delete this update");
        };
        let commands = self.commands.clone();
        tokio::spawn(async move {
            let result = client
                .status()
                .revoke(target, &recipients, Default::default())
                .await
                .map(|_| ())
                .map_err(|error| {
                    log::warn!("a status deletion failed: {error}");
                    "Could not delete this update".to_owned()
                });
            let _ = commands.send(Command::StatusDeleted { id, result });
        });
    }

    /// Removes a deleted post here, its picture or video with it.
    pub(super) fn status_deleted(&mut self, id: String, result: Result<(), String>) {
        if let Err(error) = result {
            self.emit(Event::Error(error));
            return;
        }
        let Some(me) = self.me_pn.clone().or_else(|| self.me_lid.clone()) else {
            return;
        };
        let until = crate::util::now().saturating_add(LIFETIME + CLOCK_SKEW);
        match self.archive.revoke_status(&me, &id, until) {
            Ok(_) => {
                self.prune_status_media();
                self.emit_statuses();
            }
            Err(error) => log::warn!("could not remove a deleted status: {error}"),
        }
    }

    /// Sends the window everyone whose updates are muted.
    pub(super) fn emit_status_mutes(&self) {
        match self.archive.status_mutes() {
            Ok(ids) => self.emit(Event::StatusMutes(ids)),
            Err(error) => log::warn!("could not read status mutes: {error}"),
        }
    }

    /// Writes the account's own status audience, the phone's Status privacy,
    /// over the setting the phone last sent, so what this window does not
    /// show (custom lists, sharing elsewhere) stays as the phone left it.
    pub(super) fn set_status_privacy(&mut self, audience: Audience) {
        let Some(client) = self.client.clone() else {
            self.emit(Event::StatusPrivacySaved(Err(
                "Connect to WhatsApp to change this".into(),
            )));
            return;
        };
        let base = client.status().audience();
        // People the phone already lists keep the id it lists them by; new
        // ones go by privacy id where it is known, as the phone files them.
        let known: HashMap<String, String> = base
            .iter()
            .flat_map(|action| action.user_jid.iter())
            .filter_map(|wire| Some((self.canonical(&Self::jid_of(wire)?), wire.clone())))
            .collect();
        let wire_id = |id: &str| -> String {
            if let Some(wire) = known.get(id) {
                return wire.clone();
            }
            let pn = id.strip_suffix("@s.whatsapp.net");
            pn.and_then(|pn| {
                self.lid_to_pn
                    .iter()
                    .find(|(_, known)| known.as_str() == pn)
                    .map(|(lid, _)| format!("{lid}@lid"))
            })
            .unwrap_or_else(|| id.to_owned())
        };
        let at = jiff::Timestamp::now().as_millisecond();
        let value = status_privacy_value(base.as_deref(), &audience, wire_id, at);
        let commands = self.commands.clone();
        tokio::spawn(async move {
            let result = client
                .send_app_state_action(&whatsapp_rust::schemas::STATUS_PRIVACY, &[], &value)
                .await
                .map(|()| audience)
                .map_err(|error| {
                    log::warn!("status privacy not changed: {error}");
                    "Could not change your status privacy".to_owned()
                });
            let _ = commands.send(Command::StatusPrivacySent(result));
        });
    }

    pub(super) fn status_privacy_sent(&mut self, result: Result<Audience, String>) {
        match result {
            Ok(audience) => {
                self.status_privacy_written = Some(audience);
                self.load_status_audience();
                self.emit(Event::StatusPrivacySaved(Ok(())));
            }
            Err(error) => self.emit(Event::StatusPrivacySaved(Err(error))),
        }
    }

    /// Mutes or unmutes `id`'s updates here at once, and on the phone through
    /// WhatsApp's own synced mute; a refusal undoes it here.
    pub(super) fn mute_status(&mut self, id: String, muted: bool) {
        let fail = |worker: &Self, text: &str| worker.emit(Event::Error(text.to_owned()));
        // Under the canonical id, as chat mutes go out.
        let Some(jid) = Self::jid_of(&id).filter(|jid| jid.is_pn() || jid.is_lid()) else {
            return;
        };
        let Some(client) = self.client.clone() else {
            return fail(self, "Connect to WhatsApp to change this");
        };
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as i64)
            .unwrap_or_default();
        match self.archive.set_status_mute(&id, muted, at) {
            Ok(true) => self.emit_status_mutes(),
            Ok(false) => {}
            Err(error) => {
                log::warn!("could not keep a status mute: {error}");
                return fail(self, "Could not change this");
            }
        }
        let commands = self.commands.clone();
        tokio::spawn(async move {
            if let Err(error) = client
                .chat_actions()
                .set_user_status_mute(&jid, muted)
                .await
            {
                log::warn!("a status mute was refused: {error}");
                let _ = commands.send(Command::StatusMuteFailed {
                    id,
                    muted,
                    at,
                    error: "Could not change this".to_owned(),
                });
            }
        });
    }

    /// Undoes a mute WhatsApp refused, unless it has changed again since.
    pub(super) fn status_mute_failed(&mut self, id: String, muted: bool, at: i64, error: String) {
        match self.archive.set_status_mute(&id, !muted, at) {
            Ok(true) => self.emit_status_mutes(),
            Ok(false) => {}
            Err(error) => log::warn!("could not undo a status mute: {error}"),
        }
        self.emit(Event::Error(error));
    }

    /// A mute made on another device, unless one made since is kept.
    pub(super) fn status_mute_synced(&mut self, update: &wa_events::UserStatusMuteUpdate) {
        // Channels and groups have their own mutes; only people post updates.
        if !(update.jid.is_pn() || update.jid.is_lid()) {
            return;
        }
        let id = self.canonical(&update.jid);
        if self.is_me(&id) {
            return;
        }
        let at = update
            .action_timestamp
            .unwrap_or(update.timestamp)
            .as_millis();
        match self.archive.set_status_mute(&id, update.muted, at) {
            Ok(true) => self.emit_status_mutes(),
            Ok(false) => {}
            Err(error) => log::warn!("could not keep a status mute: {error}"),
        }
    }
}

/// The account's status privacy with `audience` applied over `base`, the
/// phone's last copy: its mode and people change, the rest stays. `wire_id`
/// names a canonical contact id as the setting lists it.
fn status_privacy_value(
    base: Option<&wa::sync_action_value::StatusPrivacyAction>,
    audience: &Audience,
    wire_id: impl Fn(&str) -> String,
    at: i64,
) -> wa::SyncActionValue {
    use wa::sync_action_value::status_privacy_action::StatusDistributionMode as Mode;
    let mode = match audience.mode {
        AudienceMode::Contacts => Mode::CONTACTS,
        AudienceMode::Except => Mode::DENY_LIST,
        AudienceMode::Only => Mode::ALLOW_LIST,
    };
    let mut action = base.cloned().unwrap_or_default();
    action.mode = Some(mode.into());
    // shortcut: what a phone means by more than one mode is unknown, so a
    // list of them becomes this one; revisit if a phone sends several.
    if !action.modes.is_empty() {
        action.modes = vec![mode.into()];
    }
    action.user_jid = match audience.mode {
        AudienceMode::Contacts => Vec::new(),
        AudienceMode::Except | AudienceMode::Only => {
            audience.selected.iter().map(|id| wire_id(id)).collect()
        }
    };
    // A custom list no longer picks the audience.
    for list in &mut action.custom_lists {
        list.is_selected = Some(false);
    }
    let mut value = wa::SyncActionValue::default();
    value.status_privacy = whatsapp_rust::prelude::MessageField::some(action);
    value.timestamp = Some(at);
    value
}

/// Builds, uploads and sends one post, and keeps its picture or video where
/// a downloaded one would be, so it shows without downloading it again.
async fn publish(
    client: &Client,
    draft: Draft,
    recipients: &[Jid],
    privacy: whatsapp_rust::StatusPrivacySetting,
    dir: &Path,
    me: &str,
) -> Result<StatusPost, String> {
    let caption = Some(draft.text.trim())
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let (message, media) = match &draft.media {
        None => {
            let mut message = wa::Message::default();
            message.extended_text_message = MessageField::some({
                let mut text = wa::message::ExtendedTextMessage::default();
                text.text = caption;
                text.background_argb = Some(draft.background);
                text.text_argb = Some(0xFFFF_FFFF);
                text.font = Some(wa::message::extended_text_message::FontType::SYSTEM);
                text
            });
            (message, None)
        }
        Some(path) => {
            let size = tokio::fs::metadata(path)
                .await
                .map_err(|_| "Could not read that file".to_owned())?
                .len();
            if size > crate::status::MEDIA_LIMIT {
                return Err("A status photo or video can be up to 64 MB".to_owned());
            }
            let bytes = tokio::fs::read(path)
                .await
                .map_err(|_| "Could not read that file".to_owned())?;
            let mime = mime_guess2::from_path(path)
                .first_or_octet_stream()
                .to_string();
            if mime == "video/mp4" {
                let seconds = mp4::Mp4Reader::read_header(std::io::Cursor::new(&bytes), size)
                    .map_err(|_| "That video could not be read".to_owned())?
                    .duration()
                    .as_secs();
                if seconds > u64::from(crate::status::VIDEO_SECONDS) {
                    return Err("A status video can be up to 60 seconds".to_owned());
                }
            } else if !matches!(mime.as_str(), "image/jpeg" | "image/png" | "image/webp") {
                // Checked before uploading: anything else would go up as a document.
                return Err("A status can be a photo or an MP4 video".to_owned());
            }
            let mut prepared = prepare_media(client, bytes, &mime, None, false, None).await?;
            if let Some(image) = prepared.message.image_message.as_option_mut() {
                image.caption = caption;
            } else if let Some(video) = prepared.message.video_message.as_option_mut() {
                video.caption = caption;
            } else {
                return Err("A status can be a photo or an MP4 video".to_owned());
            }
            (prepared.message, Some((prepared.bytes, prepared.mime)))
        }
    };
    let options = whatsapp_rust::StatusSendOptions::default().with_privacy(privacy);
    let sent = client
        .status()
        .send_raw(message.clone(), recipients, options)
        .await
        .map_err(|error| {
            log::warn!("a status post failed: {error}");
            "Could not post your status".to_owned()
        })?;
    let id = sent.message_id.into_string();
    if let Some((bytes, mime)) = media {
        let path = media_path(dir, me, &id, &mime, None);
        let kept = tokio::fs::create_dir_all(dir).await.is_ok()
            && tokio::fs::write(&path, bytes).await.is_ok();
        if !kept {
            log::warn!("could not keep a posted status's media; it downloads instead");
        }
    }
    Ok(StatusPost {
        id,
        raw: message.encode_to_vec(),
        posted_at: crate::util::now(),
        recipients: recipients.iter().map(ToString::to_string).collect(),
    })
}

/// The file name, before its extension, of an update's downloaded media:
/// what `media_path` gives it.
fn status_stem(sender: &str, id: &str) -> String {
    format!("{}-{}", sanitize(sender), sanitize(id))
}

/// The picture or video an update carries, with its type.
fn status_media(raw: &wa::Message) -> Option<(Box<dyn Downloadable>, String)> {
    let base = raw.outer_base();
    if let Some(image) = base.image_message.as_option() {
        return Some((
            Box::new(image.clone()),
            image.mimetype.clone().unwrap_or_default(),
        ));
    }
    let video = base.video_message.as_option()?;
    Some((
        Box::new(video.clone()),
        video.mimetype.clone().unwrap_or_default(),
    ))
}

const STATUS_BROADCAST: &str = crate::status::BROADCAST;

impl Worker {
    /// Quotes an update for a reply in its author's chat, as the phone does:
    /// the context names `status@broadcast` as the quote's chat and the author
    /// as its sender. The update must still be in the archive.
    pub(super) fn status_quote(
        &self,
        chat: &str,
        id: &str,
    ) -> Result<(wa::ContextInfo, Quoted), Refusal> {
        let unavailable = Refusal::QuoteUnavailable;
        let author = self.canonical_str(chat);
        let raw = self
            .archive
            .status_raw(&author, id)
            .map_err(|_| unavailable)?
            .ok_or(unavailable)?;
        let original = wa::Message::decode_from_slice(&raw).map_err(|_| unavailable)?;
        let content = shown(&original).ok_or(unavailable)?;
        let jid = Self::jid_of(chat).ok_or(unavailable)?;
        let mut context = whatsapp_rust::wacore::proto_helpers::build_quote_context_with_info(
            id.to_owned(),
            &jid,
            &Jid::status_broadcast(),
            &jid,
            &original,
        );
        silence_everyone(&mut context);
        let shown = Quoted {
            chat: Some(STATUS_BROADCAST.to_owned()),
            labelled: Some(content.labelled()),
            summary: content.summary(),
            sender_name: self.name_for(&author),
            sender: author,
            id: id.to_owned(),
            mentions: Vec::new(),
        };
        Ok((context, shown))
    }
}

/// The id of the update this message deletes, if it is a deletion.
fn revoked_id(raw: &wa::Message) -> Option<&str> {
    let protocol = raw.outer_base().protocol_message.as_option()?;
    if protocol.r#type != Some(wa::message::protocol_message::Type::REVOKE) {
        return None;
    }
    protocol
        .key
        .as_option()?
        .id
        .as_deref()
        .filter(|id| !id.is_empty())
}

/// What an update shows. Only text, image, video and audio are kept.
fn shown(raw: &wa::Message) -> Option<Content> {
    classify(raw).filter(|content| {
        matches!(
            content,
            Content::Text { .. }
                | Content::Image { .. }
                | Content::Video { .. }
                | Content::Audio { .. }
        )
    })
}

fn status_item(record: StatusRecord, dir: &Path) -> Option<Item> {
    let raw = wa::Message::decode_from_slice(&record.raw).ok()?;
    let base = raw.outer_base();
    let mut content = shown(&raw)?;
    // Named as `download_status` names it, from the protocol's own type.
    if let (Content::Image { media, .. } | Content::Video { media, .. }, Some((_, mime))) =
        (&mut content, status_media(&raw))
    {
        let path = media_path(dir, &record.sender, &record.id, &mime, None);
        media.path = path.is_file().then_some(path);
    }
    let thumbnail = base
        .image_message
        .as_option()
        .and_then(|image| image.jpeg_thumbnail.as_deref())
        .or_else(|| {
            base.video_message
                .as_option()
                .and_then(|video| video.jpeg_thumbnail.as_deref())
        })
        .map(<[u8]>::to_vec)
        .filter(|bytes| !bytes.is_empty() && bytes.len() <= crate::status::THUMBNAIL_LIMIT);
    Some(Item {
        content,
        thumbnail,
        background: base
            .extended_text_message
            .as_option()
            .and_then(|text| text.background_argb),
        id: record.id,
        sender: record.sender,
        own: record.own,
        name: record.name,
        timestamp: record.posted_at,
        seen: record.seen,
        viewers: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::receipt_tests::{ME, PEER, worker};
    use super::*;

    const OTHER: &str = "15550003333@s.whatsapp.net";

    #[test]
    fn a_status_privacy_change_keeps_what_the_phone_set_that_it_does_not_show() {
        use wa::sync_action_value::status_privacy_action::{
            CustomList, StatusDistributionMode as Mode,
        };
        let mut base = wa::sync_action_value::StatusPrivacyAction::default();
        base.mode = Some(Mode::CUSTOM_LIST.into());
        base.user_jid = vec!["111@lid".into()];
        base.share_to_fb = Some(true);
        base.custom_lists = vec![{
            let mut list = CustomList::default();
            list.name = Some("Friends".into());
            list.is_selected = Some(true);
            list
        }];
        let mut except = Audience::new(AudienceMode::Except);
        except.selected.extend([PEER.to_owned(), OTHER.to_owned()]);
        let wire = |id: &str| {
            if id == PEER {
                "222@lid".to_owned()
            } else {
                id.to_owned()
            }
        };

        let value = status_privacy_value(Some(&base), &except, wire, 42);
        let action = value.status_privacy.as_option().unwrap();
        assert_eq!(action.mode.unwrap().as_known(), Some(Mode::DENY_LIST));
        let mut listed = action.user_jid.clone();
        listed.sort();
        assert_eq!(listed, vec![OTHER.to_owned(), "222@lid".to_owned()]);
        assert_eq!(action.share_to_fb, Some(true));
        assert_eq!(action.custom_lists[0].name.as_deref(), Some("Friends"));
        assert_eq!(action.custom_lists[0].is_selected, Some(false));
        assert_eq!(value.timestamp, Some(42));

        let contacts = Audience::new(AudienceMode::Contacts);
        let value = status_privacy_value(None, &contacts, wire, 43);
        let action = value.status_privacy.as_option().unwrap();
        assert_eq!(action.mode.unwrap().as_known(), Some(Mode::CONTACTS));
        assert!(action.user_jid.is_empty());
    }

    fn info(sender: &str, id: &str, at: i64) -> MessageInfo {
        MessageInfo {
            id: id.into(),
            source: MessageSource {
                chat: Jid::status_broadcast(),
                sender: sender.parse().unwrap(),
                ..Default::default()
            },
            timestamp: whatsapp_rust::wacore::time::from_secs(at).unwrap(),
            ..Default::default()
        }
    }

    fn text(words: &str) -> Arc<wa::Message> {
        let mut message = wa::Message::default();
        message.conversation = Some(words.into());
        Arc::new(message)
    }

    fn revoke(id: &str) -> Arc<wa::Message> {
        let mut key = wa::MessageKey::default();
        key.id = Some(id.into());
        key.remote_jid = Some(STATUS_BROADCAST.into());
        let mut protocol = wa::message::ProtocolMessage::default();
        protocol.r#type = Some(wa::message::protocol_message::Type::REVOKE);
        protocol.key = MessageField::some(key);
        let mut message = wa::Message::default();
        message.protocol_message = MessageField::some(protocol);
        Arc::new(message)
    }

    fn shown_ids(events: &std::sync::mpsc::Receiver<Event>) -> Option<Vec<String>> {
        events
            .try_iter()
            .filter_map(|event| match event {
                Event::Statuses(items) => Some(items.into_iter().map(|item| item.id).collect()),
                _ => None,
            })
            .last()
    }

    fn published(events: &std::sync::mpsc::Receiver<Event>) -> Vec<Result<(), String>> {
        events
            .try_iter()
            .filter_map(|event| match event {
                Event::StatusPublished(result) => Some(result),
                _ => None,
            })
            .collect()
    }

    fn contact(id: &str, saved: Option<&str>) -> Contact {
        Contact {
            id: id.into(),
            full_name: saved.map(Into::into),
            first_name: None,
            push_name: Some("pushed".into()),
        }
    }

    #[tokio::test]
    async fn a_post_goes_to_saved_contacts_and_never_before_the_blocklist_is_known() {
        let (mut worker, events, _commands, _runtime) = worker();
        const BLOCKED: &str = "15550004444@s.whatsapp.net";
        const HIDDEN: &str = "777@lid";
        for (id, saved) in [
            (PEER, Some("Peer")),
            (OTHER, None),
            (BLOCKED, Some("Blocked")),
            (HIDDEN, Some("Hidden")),
            (ME, Some("Me")),
        ] {
            worker.contacts.insert(id.into(), contact(id, saved));
        }
        let draft = Draft {
            text: "Hello".into(),
            background: crate::status::BACKGROUNDS[0],
            media: None,
        };
        let everyone = Audience::new(AudienceMode::Contacts);

        // Until the blocklist is read, a blocked contact could be among them.
        worker.blocklist = Default::default();
        worker.publish_status(draft.clone(), everyone.clone()).await;
        assert!(matches!(&published(&events)[..], [Err(error)] if error.contains("loading")));
        assert!(!worker.status_posting);

        worker.blocklist.ids = Some([BLOCKED.to_owned()].into());
        let ids = |audience: &Audience, worker: &Worker| -> Vec<String> {
            worker
                .status_recipients(audience)
                .iter()
                .map(ToString::to_string)
                .collect()
        };
        assert_eq!(ids(&everyone, &worker), [PEER, HIDDEN]);
        // An exception could name the contact behind a privacy id.
        let mut except = Audience::new(AudienceMode::Except);
        except.selected.insert(OTHER.into());
        assert_eq!(ids(&except, &worker), [PEER]);
        except.selected.insert(PEER.into());
        assert!(ids(&except, &worker).is_empty());
        // Only someone unsaved, or ourselves, reaches nobody.
        let mut only = Audience::new(AudienceMode::Only);
        only.selected = [OTHER.to_owned(), ME.to_owned(), BLOCKED.to_owned()].into();
        assert!(ids(&only, &worker).is_empty());
        worker.publish_status(draft.clone(), only).await;
        assert!(matches!(&published(&events)[..], [Err(error)] if error.contains("saved contact")));

        // Nothing to write, or too much.
        let mut empty = draft.clone();
        empty.text = "  ".into();
        worker.publish_status(empty, everyone.clone()).await;
        let mut long = draft.clone();
        long.text = "x".repeat(crate::status::TEXT_LIMIT + 1);
        worker.publish_status(long, everyone.clone()).await;
        assert_eq!(published(&events).len(), 2);

        // Not connected: refused before anything goes out.
        worker.publish_status(draft, everyone).await;
        assert!(matches!(&published(&events)[..], [Err(error)] if error.contains("Connect")));
        assert!(!worker.status_posting);
    }

    const SAVED: &str = "15550005555@s.whatsapp.net";

    /// A worker whose library, and only its library, knows SAVED's privacy id
    /// is 999, with PEER and SAVED saved and nobody blocked. The directory
    /// holds the library's store.
    async fn privacy_id_worker() -> (Worker, tempfile::TempDir) {
        let directory = tempfile::tempdir().unwrap();
        let store = whatsapp_rust::store::SqliteStore::open(
            &directory.path().join("fixture.db").to_string_lossy(),
        )
        .await
        .unwrap();
        // Build only: never run or spawn this bot, so the fixture stays offline.
        let bot = Bot::builder().with_backend(store).build().await.unwrap();
        let client = bot.client();
        client
            .add_lid_pn_mapping(
                "999",
                "15550005555",
                whatsapp_rust::wacore::types::lid_pn::LearningSource::Usync,
            )
            .await
            .unwrap();
        let (mut worker, _events, _commands, _runtime) = worker();
        worker.client = Some(client);
        worker.blocklist.ids = Some(Default::default());
        for id in [PEER, SAVED] {
            worker
                .contacts
                .insert(id.into(), contact(id, Some("Saved")));
        }
        (worker, directory)
    }

    fn recipients(worker: &Worker, audience: &Audience) -> Vec<String> {
        worker
            .status_recipients(audience)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// The phone lists exceptions by privacy id, and contacts are saved under
    /// numbers. One the library can match leaves out that contact alone; one
    /// nobody can match leaves out every contact whose privacy id is unknown,
    /// since that person could be any of them.
    #[tokio::test]
    async fn an_exception_named_by_privacy_id_never_reaches_its_contact() {
        let (mut worker, _directory) = privacy_id_worker().await;
        let excepting = |id: &str| {
            let mut except = Audience::new(AudienceMode::Except);
            except.selected.insert(id.into());
            except
        };

        // Known only to the library: matched to the number, then left out.
        let except = worker.resolve_privacy_ids(excepting("999@lid")).await;
        assert_eq!(except.selected, [SAVED.to_owned()].into());
        assert_eq!(recipients(&worker, &except), [PEER]);

        // Matched by nobody: SAVED is known to be 999, so not them, but PEER's
        // privacy id is unknown and PEER could be them.
        let except = worker.resolve_privacy_ids(excepting("888@lid")).await;
        assert_eq!(except.selected, ["888@lid".to_owned()].into());
        assert_eq!(recipients(&worker, &except), [SAVED]);
        // Once PEER's privacy id is known to be another, PEER is not them.
        worker.learn_lid("222", PEER.trim_end_matches("@s.whatsapp.net"));
        assert_eq!(recipients(&worker, &except), [SAVED, PEER]);
    }

    /// The same for someone blocked by privacy id, whatever the audience.
    #[tokio::test]
    async fn a_contact_blocked_by_privacy_id_never_gets_a_post() {
        let (mut worker, _directory) = privacy_id_worker().await;
        let everyone = Audience::new(AudienceMode::Contacts);
        let mut only = Audience::new(AudienceMode::Only);
        only.selected = [PEER.to_owned(), SAVED.to_owned()].into();

        // Known only to the library: the blocklist moves to the number.
        worker.blocklist.ids = Some(["999@lid".to_owned()].into());
        let everyone = worker.resolve_privacy_ids(everyone).await;
        assert!(worker.blocklist.contains(SAVED));
        assert_eq!(recipients(&worker, &everyone), [PEER]);
        assert_eq!(recipients(&worker, &only), [PEER]);

        // Matched by nobody: PEER, whose privacy id is unknown, could be them.
        worker.blocklist.ids = Some(["888@lid".to_owned()].into());
        let everyone = worker.resolve_privacy_ids(everyone).await;
        assert_eq!(recipients(&worker, &everyone), [SAVED]);
        assert_eq!(recipients(&worker, &only), [SAVED]);
        worker.learn_lid("222", PEER.trim_end_matches("@s.whatsapp.net"));
        assert_eq!(recipients(&worker, &everyone), [SAVED, PEER]);
    }

    #[test]
    fn a_post_is_filed_as_ours_with_its_audience_and_deleted_here_once_whatsapp_takes_it() {
        let (mut worker, events, _commands, _runtime) = worker();
        let raw = text("Posted here").encode_to_vec();
        worker.status_posting = true;
        worker.status_published(Ok(StatusPost {
            id: "post".into(),
            raw,
            posted_at: crate::util::now(),
            recipients: vec![PEER.into()],
        }));
        assert!(!worker.status_posting);
        let mut items = None;
        let mut done = Vec::new();
        for event in events.try_iter() {
            match event {
                Event::Statuses(shown) => items = Some(shown),
                Event::StatusPublished(result) => done.push(result),
                _ => {}
            }
        }
        let items = items.expect("the list refreshed");
        assert_eq!(items.len(), 1);
        assert_eq!(
            (items[0].id.as_str(), items[0].sender.as_str(), items[0].own),
            ("post", ME, true)
        );
        assert_eq!(done, [Ok(())]);
        assert_eq!(
            worker.archive.status_audience("post").unwrap(),
            Some(vec![PEER.to_owned()])
        );

        // A failed post files nothing and says why.
        worker.status_published(Err("Could not post your status".into()));
        assert!(matches!(&published(&events)[..], [Err(_)]));

        // A post from the phone has no audience here, so it is not deleted here.
        worker.delete_status("from-phone".into());
        assert!(events.try_iter().any(|event| matches!(
            event,
            Event::Error(error) if error.contains("another device")
        )));

        // WhatsApp refused the deletion: the post stays.
        worker.status_deleted("post".into(), Err("Could not delete this update".into()));
        assert!(
            events
                .try_iter()
                .any(|event| matches!(event, Event::Error(_)))
        );
        assert!(worker.archive.status_audience("post").unwrap().is_some());

        worker.status_deleted("post".into(), Ok(()));
        assert_eq!(shown_ids(&events), Some(Vec::new()));
        assert_eq!(worker.archive.status_audience("post").unwrap(), None);
    }

    #[test]
    fn a_received_update_is_kept_apart_from_chats() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&text("A day outside"), &info(PEER, "one", now));
        let items: Vec<_> = events
            .try_iter()
            .filter_map(|event| match event {
                Event::Statuses(items) => Some(items),
                Event::Incoming { .. } | Event::Messages { .. } | Event::Chats(_) => {
                    panic!("a status reached the chats: {event:?}")
                }
                _ => None,
            })
            .last()
            .unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!((items[0].sender.as_str(), items[0].own), (PEER, false));
        assert!(matches!(&items[0].content, Content::Text { text, .. } if text == "A day outside"));
        assert!(worker.archive.chat(STATUS_BROADCAST).unwrap().is_none());
        assert!(worker.archive.chat(PEER).unwrap().is_none());
        assert!(
            worker
                .archive
                .message(STATUS_BROADCAST, "one")
                .unwrap()
                .is_none()
        );
        // Delivered again, nothing changes and nothing is sent.
        worker.ingest(&text("A day outside"), &info(PEER, "one", now));
        assert_eq!(shown_ids(&events), None);
    }

    #[test]
    fn a_reply_quotes_the_update_in_its_authors_chat() {
        let (mut worker, _events, _commands, _runtime) = worker();
        worker.ingest(
            &text("A day outside"),
            &info(PEER, "one", crate::util::now()),
        );
        let target = |id: &str| crate::model::ReplyTarget {
            id: id.into(),
            chat: Some(STATUS_BROADCAST.into()),
        };
        let (context, shown) = worker
            .quote_target(PEER, Some(&target("one")))
            .unwrap()
            .unwrap();
        assert_eq!(context.remote_jid.as_deref(), Some(STATUS_BROADCAST));
        assert_eq!(context.participant.as_deref(), Some(PEER));
        assert_eq!(context.stanza_id.as_deref(), Some("one"));
        assert_eq!(
            context
                .quoted_message
                .as_option()
                .unwrap()
                .conversation
                .as_deref(),
            Some("A day outside")
        );
        assert_eq!(shown.chat.as_deref(), Some(STATUS_BROADCAST));
        assert_eq!(
            (shown.sender.as_str(), shown.summary.as_str()),
            (PEER, "A day outside")
        );
        // Another author's chat, or an update that is gone, quotes nothing.
        for (chat, id) in [(OTHER, "one"), (PEER, "gone")] {
            assert_eq!(
                worker.quote_target(chat, Some(&target(id))).err(),
                Some(Refusal::QuoteUnavailable)
            );
        }
    }

    #[test]
    fn updates_wait_for_the_locks_to_be_known() {
        let (mut worker, events, _commands, _runtime) = worker();
        worker.privacy_ready = false;
        worker.ingest(
            &text("Hidden for now"),
            &info(PEER, "one", crate::util::now()),
        );
        assert_eq!(shown_ids(&events), None);
        worker.privacy_ready = true;
        worker.emit_statuses();
        assert_eq!(shown_ids(&events), Some(vec!["one".to_owned()]));
    }

    #[test]
    fn only_its_author_can_delete_an_update_and_a_late_copy_stays_deleted() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&text("Stays"), &info(PEER, "one", now));
        worker.ingest(&revoke("one"), &info(OTHER, "r1", now));
        assert_eq!(shown_ids(&events), Some(vec!["one".to_owned()]));
        worker.ingest(&revoke("one"), &info(PEER, "r2", now));
        assert_eq!(shown_ids(&events), Some(vec![]));
        worker.ingest(&text("Stays"), &info(PEER, "one", now));
        assert_eq!(shown_ids(&events), None);
        assert!(worker.archive.statuses(now).unwrap().is_empty());
    }

    #[test]
    fn expired_and_unsupported_updates_are_not_kept() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&text("Yesterday"), &info(PEER, "old", now - LIFETIME));
        let mut place = wa::Message::default();
        place.location_message = MessageField::some(Default::default());
        worker.ingest(&Arc::new(place), &info(PEER, "place", now));
        assert_eq!(shown_ids(&events), None);
        assert!(worker.archive.statuses(now).unwrap().is_empty());
    }

    #[test]
    fn history_brings_our_own_and_contacts_updates_but_no_chat() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        let post = |participant: Option<&str>, id: &str, own: bool| {
            let mut key = wa::MessageKey::default();
            key.remote_jid = Some(STATUS_BROADCAST.into());
            key.id = Some(id.into());
            key.from_me = Some(own);
            key.participant = participant.map(Into::into);
            let mut update = wa::WebMessageInfo::default();
            update.key = MessageField::some(key);
            update.message = MessageField::some((*text(id)).clone());
            update.message_timestamp = Some(now as u64);
            update
        };
        let mut elsewhere = post(Some(PEER), "dm", false);
        elsewhere.key.as_option_mut().unwrap().remote_jid = Some(PEER.into());
        worker.ingest_status_history(&[
            post(Some(PEER), "theirs", false),
            post(None, "mine", true),
            post(None, "nobody", false),
            elsewhere,
        ]);
        let saved = worker.archive.statuses(now).unwrap();
        let mut ids: Vec<_> = saved.iter().map(|row| (row.id.as_str(), row.own)).collect();
        ids.sort();
        assert_eq!(ids, [("mine", true), ("theirs", false)]);
        assert!(saved.iter().any(|row| row.own && worker.is_me(&row.sender)));
        assert!(worker.archive.chat(STATUS_BROADCAST).unwrap().is_none());
        assert!(shown_ids(&events).is_some());
    }

    fn picture() -> Arc<wa::Message> {
        let mut image = wa::message::ImageMessage::default();
        image.mimetype = Some("image/jpeg".into());
        let mut message = wa::Message::default();
        message.image_message = MessageField::some(image);
        Arc::new(message)
    }

    fn media_results(events: &std::sync::mpsc::Receiver<Event>) -> Vec<Result<PathBuf, String>> {
        events
            .try_iter()
            .filter_map(|event| match event {
                Event::StatusMedia { result, .. } => Some(result),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_downloaded_picture_is_reused_and_goes_with_its_update() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&picture(), &info(PEER, "pic", now));
        // Offline with nothing downloaded, it says so.
        worker.download_status(PEER.into(), "pic".into());
        assert!(matches!(&media_results(&events)[..], [Err(_)]));
        // A file already here is used without a connection.
        let path = media_path(&worker.status_media_dir(), PEER, "pic", "image/jpeg", None);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"jpeg").unwrap();
        worker.download_status(PEER.into(), "pic".into());
        assert_eq!(media_results(&events), [Ok(path.clone())]);
        worker.emit_statuses();
        let items = events
            .try_iter()
            .filter_map(|event| match event {
                Event::Statuses(items) => Some(items),
                _ => None,
            })
            .last()
            .unwrap();
        assert_eq!(
            items[0].media().and_then(|media| media.path.clone()),
            Some(path.clone())
        );
        // Its author deletes it: the file goes too.
        worker.ingest(&revoke("pic"), &info(PEER, "r", now));
        assert!(!path.exists());
        // One finishing after its update went is not kept.
        std::fs::write(&path, b"jpeg").unwrap();
        worker.status_downloaded(PEER.into(), "pic".into(), Ok(path.clone()));
        assert!(matches!(&media_results(&events)[..], [Err(_)]));
        assert!(!path.exists());
    }

    #[test]
    fn only_files_of_kept_updates_and_downloads_in_progress_stay() {
        let (mut worker, _events, _commands, _runtime) = worker();
        worker.ingest(&picture(), &info(PEER, "pic", crate::util::now()));
        let dir = worker.status_media_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let kept = media_path(&dir, PEER, "pic", "image/jpeg", None);
        let stray = media_path(&dir, OTHER, "gone", "image/jpeg", None);
        let staging = dir.join(".partial.jpg.0123.part");
        for path in [&kept, &stray, &staging] {
            std::fs::write(path, b"x").unwrap();
        }
        worker.prune_status_media();
        assert!(kept.exists() && staging.exists());
        assert!(!stray.exists());
    }

    fn seen_ids(events: &std::sync::mpsc::Receiver<Event>) -> Option<Vec<String>> {
        events
            .try_iter()
            .filter_map(|event| match event {
                Event::Statuses(items) => Some(
                    items
                        .into_iter()
                        .filter(|item| item.seen)
                        .map(|item| item.id)
                        .collect(),
                ),
                _ => None,
            })
            .last()
    }

    fn status_receipt(kind: ReceiptType, actor: &str, author: Option<&str>) -> wa_events::Receipt {
        wa_events::Receipt::builder()
            .message_ids(vec!["one".into()])
            .source(MessageSource {
                chat: Jid::status_broadcast(),
                sender: actor.parse().unwrap(),
                recipient: author.map(|author| author.parse().unwrap()),
                ..Default::default()
            })
            .timestamp(whatsapp_rust::wacore::time::now_utc())
            .r#type(kind)
            .offline(false)
            .build()
    }

    #[test]
    fn opening_an_update_marks_it_seen_once() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&text("Hi"), &info(PEER, "one", now));
        let _ = seen_ids(&events);
        worker.see_status(PEER.into(), "one".into());
        assert_eq!(seen_ids(&events), Some(vec!["one".to_owned()]));
        // Again: nothing new, nothing told.
        worker.see_status(PEER.into(), "one".into());
        assert_eq!(seen_ids(&events), None);
    }

    #[test]
    fn our_view_on_the_phone_counts_and_others_views_of_ours_name_who_saw_it() {
        let (mut worker, events, _commands, _runtime) = worker();
        let now = crate::util::now();
        worker.ingest(&text("Hi"), &info(PEER, "one", now));
        worker.ingest(&text("Mine"), &info(ME, "one", now));
        let _ = seen_ids(&events);
        let viewers = |events: &std::sync::mpsc::Receiver<Event>| {
            events
                .try_iter()
                .filter_map(|event| match event {
                    Event::Statuses(items) => Some(items),
                    _ => None,
                })
                .last()
                .map(|items| {
                    items
                        .into_iter()
                        .map(|item| (item.own, item.seen, item.viewers.len()))
                        .collect::<Vec<_>>()
                })
        };
        // Someone reading our update with the same id: who saw ours, and
        // the contact's stays unseen.
        worker.on_receipt(&status_receipt(ReceiptType::Read, OTHER, Some(ME)));
        let mut shown = viewers(&events).expect("the list refreshed");
        shown.sort();
        assert_eq!(shown, [(false, false, 0), (true, false, 1)]);
        // Again, or played: still one view.
        worker.on_receipt(&status_receipt(ReceiptType::Played, OTHER, Some(ME)));
        assert_eq!(viewers(&events), None);
        // Delivery is not a view.
        worker.on_receipt(&status_receipt(ReceiptType::Delivered, PEER, Some(ME)));
        assert_eq!(viewers(&events), None);
        // Our phone read the contact's.
        worker.on_receipt(&status_receipt(ReceiptType::ReadSelf, ME, Some(PEER)));
        assert_eq!(seen_ids(&events), Some(vec!["one".to_owned()]));
    }

    fn mutes(events: &std::sync::mpsc::Receiver<Event>) -> Option<Vec<String>> {
        events
            .try_iter()
            .filter_map(|event| match event {
                Event::StatusMutes(ids) => Some(ids),
                _ => None,
            })
            .last()
    }

    fn mute_update(jid: &str, muted: bool, at: i64) -> wa_events::UserStatusMuteUpdate {
        let at = whatsapp_rust::wacore::time::from_millis(at).unwrap();
        wa_events::UserStatusMuteUpdate::builder()
            .jid(jid.parse().unwrap())
            .muted(muted)
            .timestamp(at)
            .action_timestamp(at)
            .action(Box::default())
            .from_full_sync(false)
            .build()
    }

    #[test]
    fn a_mute_from_the_phone_applies_unless_a_newer_one_is_kept() {
        let (mut worker, events, _commands, _runtime) = worker();
        worker.status_mute_synced(&mute_update(PEER, true, 2000));
        assert_eq!(mutes(&events), Some(vec![PEER.to_owned()]));
        // A replay of an older unmute, a group's, or our own: nothing.
        worker.status_mute_synced(&mute_update(PEER, false, 1000));
        worker.status_mute_synced(&mute_update("123-456@g.us", true, 3000));
        worker.status_mute_synced(&mute_update(ME, true, 3000));
        assert_eq!(mutes(&events), None);
        worker.status_mute_synced(&mute_update(PEER, false, 3000));
        assert_eq!(mutes(&events), Some(Vec::new()));
    }

    #[test]
    fn a_refused_mute_is_undone_unless_it_changed_since() {
        let (mut worker, events, _commands, _runtime) = worker();
        worker.archive.set_status_mute(PEER, true, 1000).unwrap();
        worker.status_mute_failed(PEER.into(), true, 1000, "Could not change this".into());
        let shown: Vec<_> = events.try_iter().collect();
        assert!(
            shown
                .iter()
                .any(|event| matches!(event, Event::StatusMutes(ids) if ids.is_empty()))
        );
        assert!(shown.iter().any(|event| matches!(event, Event::Error(_))));
        // Muted again on the phone after the refused change: that stays.
        worker.status_mute_synced(&mute_update(PEER, true, 2000));
        let _ = mutes(&events);
        worker.status_mute_failed(PEER.into(), true, 1500, "Could not change this".into());
        assert_eq!(mutes(&events), None);
        assert_eq!(
            worker.archive.status_mutes().unwrap(),
            vec![PEER.to_owned()]
        );
    }

    #[test]
    fn a_status_receipt_never_reads_a_chat() {
        let (mut worker, _events, _commands, _runtime) = worker();
        let now = crate::util::now();
        // A message from the author in our chat, with the same id as their update.
        let mut row = crate::archive::tests::message(PEER, "one", now, false);
        row.sender = PEER.into();
        worker.archive.ensure_chat(PEER, "Peer").unwrap();
        worker.archive.insert_message(&row, None).unwrap();
        worker.archive.bump_unread(PEER).unwrap();
        worker.ingest(&text("Update"), &info(PEER, "one", now));
        for kind in [
            ReceiptType::ReadSelf,
            ReceiptType::Read,
            ReceiptType::Played,
        ] {
            let receipt = wa_events::Receipt::builder()
                .message_ids(vec!["one".into()])
                .source(MessageSource {
                    chat: Jid::status_broadcast(),
                    sender: PEER.parse().unwrap(),
                    ..Default::default()
                })
                .timestamp(whatsapp_rust::wacore::time::now_utc())
                .r#type(kind)
                .offline(false)
                .build();
            worker.on_receipt(&receipt);
        }
        let chat = worker.archive.chat(PEER).unwrap().unwrap();
        assert_eq!(chat.unread, 1);
        assert!(worker.archive.chat(STATUS_BROADCAST).unwrap().is_none());
    }
}
