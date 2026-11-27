//! Status updates of the last day, in the account's encrypted archive and
//! never as chat rows: a `status@broadcast` chat must not reach the list.
//!
//! An update is kept as the protocol message it arrived as, so its caption and
//! media keys are there when it is shown. A deletion is remembered until the
//! update it names would have expired, so a late or repeated delivery cannot
//! bring it back. Both tables are bounded per author before overall, so one
//! contact cannot push out everyone else's.

use rusqlite::params;

use super::{Archive, Batch, Result};
use crate::status::{
    CLOCK_SKEW, LIFETIME, LIMIT, PER_SENDER, RAW_LIMIT, REVOKE_LIMIT, REVOKE_PER_SENDER,
};

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS status_updates (
    sender TEXT NOT NULL,
    id TEXT NOT NULL,
    posted_at INTEGER NOT NULL,
    own INTEGER NOT NULL,
    name TEXT,
    raw BLOB NOT NULL,
    PRIMARY KEY (sender, id)
);
CREATE INDEX IF NOT EXISTS status_updates_by_time ON status_updates (posted_at);
CREATE TABLE IF NOT EXISTS status_revocations (
    sender TEXT NOT NULL,
    id TEXT NOT NULL,
    expires INTEGER NOT NULL,
    PRIMARY KEY (sender, id)
);
CREATE TABLE IF NOT EXISTS status_seen (
    sender TEXT NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (sender, id)
);
CREATE TABLE IF NOT EXISTS status_audiences (
    id TEXT PRIMARY KEY,
    recipients TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS status_mutes (
    id TEXT PRIMARY KEY,
    muted INTEGER NOT NULL,
    at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS status_viewers (
    id TEXT NOT NULL,
    viewer TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (id, viewer)
);
";

/// One saved update: who posted it, when, and the encoded protocol message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusRecord {
    pub sender: String,
    pub id: String,
    pub posted_at: i64,
    pub own: bool,
    pub name: Option<String>,
    pub raw: Vec<u8>,
    /// Whether we have viewed it, here or on another device. Read back by
    /// `statuses`; filing an update ignores it.
    pub seen: bool,
}

impl Archive {
    /// Files updates not seen before. A known one is left as it is, and a
    /// deleted, expired, oversized or far-future one is refused. Returns how
    /// many were added.
    pub fn add_statuses(&self, records: &[StatusRecord], now: i64) -> Result<usize> {
        let batch = Batch::begin(&self.connection)?;
        let mut added = 0;
        {
            let mut insert = batch.prepare_cached(
                "INSERT INTO status_updates (sender, id, posted_at, own, name, raw)
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6
                 WHERE NOT EXISTS
                     (SELECT 1 FROM status_revocations WHERE sender = ?1 AND id = ?2)
                 ON CONFLICT (sender, id) DO NOTHING",
            )?;
            let mut trim = batch.prepare_cached(
                "DELETE FROM status_updates WHERE sender = ?1 AND NOT own AND rowid NOT IN
                     (SELECT rowid FROM status_updates WHERE sender = ?1
                      ORDER BY posted_at DESC, id LIMIT ?2)",
            )?;
            for record in records {
                if record.sender.is_empty()
                    || record.id.is_empty()
                    || record.raw.len() > RAW_LIMIT
                    || !crate::status::alive(record.posted_at, now)
                {
                    continue;
                }
                let inserted = insert.execute(params![
                    record.sender,
                    record.id,
                    record.posted_at,
                    record.own,
                    record.name,
                    record.raw,
                ])?;
                if inserted > 0 {
                    added += inserted;
                    trim.execute(params![record.sender, PER_SENDER as i64])?;
                }
            }
        }
        batch.execute(
            "DELETE FROM status_updates WHERE rowid NOT IN
                 (SELECT rowid FROM status_updates ORDER BY own DESC, posted_at DESC, sender, id
                  LIMIT ?1)",
            [LIMIT as i64],
        )?;
        forget_unkept_views(&batch)?;
        batch.commit()?;
        Ok(added)
    }

    /// The updates still alive at `now`, newest first.
    pub fn statuses(&self, now: i64) -> Result<Vec<StatusRecord>> {
        self.connection
            .prepare_cached(
                "SELECT sender, id, posted_at, own, name, raw, EXISTS (SELECT 1 FROM status_seen s
                     WHERE s.sender = u.sender AND s.id = u.id)
                 FROM status_updates u
                 WHERE posted_at > ?1 AND posted_at <= ?2
                 ORDER BY posted_at DESC, sender, id",
            )?
            .query_map(
                params![now.saturating_sub(LIFETIME), now.saturating_add(CLOCK_SKEW)],
                |row| {
                    Ok(StatusRecord {
                        sender: row.get(0)?,
                        id: row.get(1)?,
                        posted_at: row.get(2)?,
                        own: row.get(3)?,
                        name: row.get(4)?,
                        raw: row.get(5)?,
                        seen: row.get(6)?,
                    })
                },
            )?
            .collect()
    }

    /// The protocol message of `sender`'s update `id`, while it is kept.
    pub fn status_raw(&self, sender: &str, id: &str) -> Result<Option<Vec<u8>>> {
        use rusqlite::OptionalExtension;
        self.connection
            .prepare_cached("SELECT raw FROM status_updates WHERE sender = ?1 AND id = ?2")?
            .query_row(params![sender, id], |row| row.get(0))
            .optional()
    }

    /// Who posted each kept update, and its id.
    pub fn status_keys(&self) -> Result<Vec<(String, String)>> {
        self.connection
            .prepare_cached("SELECT sender, id FROM status_updates")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    }

    /// Drops expired updates and the deletions that guarded them. Returns how
    /// many updates went.
    pub fn expire_statuses(&self, now: i64) -> Result<usize> {
        let batch = Batch::begin(&self.connection)?;
        let expired = batch.execute(
            "DELETE FROM status_updates WHERE posted_at <= ?1",
            [now.saturating_sub(LIFETIME)],
        )?;
        batch.execute("DELETE FROM status_revocations WHERE expires <= ?1", [now])?;
        forget_unkept_views(&batch)?;
        batch.commit()?;
        Ok(expired)
    }

    /// Deletes `sender`'s update `id` and remembers that until `expires`, so a
    /// copy arriving later is refused. Returns whether an update was removed.
    pub fn revoke_status(&self, sender: &str, id: &str, expires: i64) -> Result<bool> {
        let batch = Batch::begin(&self.connection)?;
        batch.execute(
            "INSERT INTO status_revocations (sender, id, expires) VALUES (?1, ?2, ?3)
             ON CONFLICT (sender, id) DO UPDATE SET expires = MAX(expires, excluded.expires)",
            params![sender, id, expires],
        )?;
        let removed = batch.execute(
            "DELETE FROM status_updates WHERE sender = ?1 AND id = ?2",
            params![sender, id],
        )?;
        forget_unkept_views(&batch)?;
        batch.execute(
            "DELETE FROM status_revocations WHERE sender = ?1 AND rowid NOT IN
                 (SELECT rowid FROM status_revocations WHERE sender = ?1
                  ORDER BY expires DESC LIMIT ?2)",
            params![sender, REVOKE_PER_SENDER as i64],
        )?;
        batch.execute(
            "DELETE FROM status_revocations WHERE rowid NOT IN
                 (SELECT rowid FROM status_revocations ORDER BY expires DESC LIMIT ?1)",
            [REVOKE_LIMIT as i64],
        )?;
        batch.commit()?;
        Ok(removed > 0)
    }

    /// Files `from`'s updates and deletions under `to`, once both are known
    /// to be one person. A deletion filed under either id wins. Returns
    /// whether anything moved.
    pub fn remap_status_identity(&self, from: &str, to: &str) -> Result<bool> {
        if from == to {
            return Ok(false);
        }
        let batch = Batch::begin(&self.connection)?;
        let moved = batch.execute(
            "UPDATE OR IGNORE status_updates SET sender = ?2 WHERE sender = ?1",
            params![from, to],
        )? + batch.execute("DELETE FROM status_updates WHERE sender = ?1", [from])?
            + batch.execute(
                "INSERT INTO status_revocations (sender, id, expires)
                 SELECT ?2, id, expires FROM status_revocations WHERE sender = ?1
                 ON CONFLICT (sender, id) DO UPDATE SET expires = MAX(expires, excluded.expires)",
                params![from, to],
            )?;
        batch.execute("DELETE FROM status_revocations WHERE sender = ?1", [from])?;
        batch.execute(
            "UPDATE OR IGNORE status_seen SET sender = ?2 WHERE sender = ?1",
            params![from, to],
        )?;
        // The newer of the two mutes wins, as it would have arriving.
        let moved = moved
            + batch.execute(
                "INSERT INTO status_mutes (id, muted, at)
                 SELECT ?2, muted, at FROM status_mutes WHERE id = ?1
                 ON CONFLICT (id) DO UPDATE SET muted = excluded.muted, at = excluded.at
                     WHERE excluded.at > status_mutes.at",
                params![from, to],
            )?;
        batch.execute("DELETE FROM status_mutes WHERE id = ?1", [from])?;
        let moved = moved
            + batch.execute(
                "UPDATE OR IGNORE status_viewers SET viewer = ?2 WHERE viewer = ?1",
                params![from, to],
            )?;
        batch.execute("DELETE FROM status_viewers WHERE viewer = ?1", [from])?;
        batch.execute(
            "DELETE FROM status_updates WHERE EXISTS (SELECT 1 FROM status_revocations r
                 WHERE r.sender = status_updates.sender AND r.id = status_updates.id)",
            [],
        )?;
        forget_unkept_views(&batch)?;
        batch.commit()?;
        Ok(moved > 0)
    }

    /// Records that we viewed `id`: `author`'s, or anyone's but our own when
    /// the author is not named. Returns whether it was unseen until now.
    pub fn see_status(&self, author: Option<&str>, id: &str) -> Result<bool> {
        Ok(self.connection.execute(
            "INSERT INTO status_seen (sender, id)
             SELECT sender, id FROM status_updates
             WHERE id = ?2 AND NOT own AND (?1 IS NULL OR sender = ?1)
             ON CONFLICT (sender, id) DO NOTHING",
            params![author, id],
        )? > 0)
    }
}

/// Forgets views of updates no longer kept, so the table stays as small as
/// the updates' own.
fn forget_unkept_views(connection: &rusqlite::Connection) -> Result<()> {
    connection.execute(
        "DELETE FROM status_seen WHERE NOT EXISTS (SELECT 1 FROM status_updates u
             WHERE u.sender = status_seen.sender AND u.id = status_seen.id)",
        [],
    )?;
    connection.execute(
        "DELETE FROM status_audiences WHERE NOT EXISTS (SELECT 1 FROM status_updates u
             WHERE u.own AND u.id = status_audiences.id)",
        [],
    )?;
    connection.execute(
        "DELETE FROM status_viewers WHERE NOT EXISTS (SELECT 1 FROM status_updates u
             WHERE u.own AND u.id = status_viewers.id)",
        [],
    )?;
    Ok(())
}

impl Archive {
    /// Mutes or unmutes `id`'s updates as of `at` (milliseconds), unless a
    /// newer change is already kept: a late or replayed sync must not undo
    /// one made since. Returns whether it applied.
    pub fn set_status_mute(&self, id: &str, muted: bool, at: i64) -> Result<bool> {
        Ok(self.connection.execute(
            "INSERT INTO status_mutes (id, muted, at) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET muted = excluded.muted, at = excluded.at
                 WHERE excluded.at >= status_mutes.at",
            params![id, muted, at],
        )? > 0)
    }

    /// Everyone whose updates are muted.
    pub fn status_mutes(&self) -> Result<Vec<String>> {
        self.connection
            .prepare_cached("SELECT id FROM status_mutes WHERE muted ORDER BY id")?
            .query_map([], |row| row.get(0))?
            .collect()
    }

    /// Records that `viewer` saw our update `id` at `at` (seconds). Only our
    /// own updates keep viewers, and a first view is not moved by a repeat.
    /// Returns whether it is new.
    pub fn add_status_viewer(&self, id: &str, viewer: &str, at: i64) -> Result<bool> {
        Ok(self.connection.execute(
            "INSERT INTO status_viewers (id, viewer, at)
             SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM status_updates WHERE own AND id = ?1)
             ON CONFLICT (id, viewer) DO NOTHING",
            params![id, viewer, at],
        )? > 0)
    }

    /// Who has seen each of our updates, as (update, viewer, when), the
    /// latest view first.
    pub fn status_viewers(&self) -> Result<Vec<(String, String, i64)>> {
        self.connection
            .prepare_cached("SELECT id, viewer, at FROM status_viewers ORDER BY at DESC, viewer")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
    }
}

impl Archive {
    /// Keeps who one of our posts went to, for as long as it lives: deleting
    /// it must reach the same people.
    pub fn keep_status_audience(&self, id: &str, recipients: &[String]) -> Result<()> {
        let recipients = serde_json::to_string(recipients)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))?;
        self.connection.execute(
            "INSERT OR REPLACE INTO status_audiences (id, recipients) VALUES (?1, ?2)",
            params![id, recipients],
        )?;
        Ok(())
    }

    /// Who our post `id` went to, when it was posted here.
    pub fn status_audience(&self, id: &str) -> Result<Option<Vec<String>>> {
        use rusqlite::OptionalExtension;
        let raw: Option<String> = self
            .connection
            .query_row(
                "SELECT recipients FROM status_audiences WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(raw.and_then(|raw| serde_json::from_str(&raw).ok()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PEER: &str = "15550002222@s.whatsapp.net";

    fn record(id: &str, at: i64) -> StatusRecord {
        StatusRecord {
            sender: PEER.into(),
            id: id.into(),
            posted_at: at,
            own: false,
            name: Some("Ada".into()),
            raw: b"fixture".to_vec(),
            seen: false,
        }
    }

    #[test]
    fn an_update_survives_reopening_never_becomes_a_chat_and_expires() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("archive.db");
        let key = [17; 32];
        let row = record("post", 1000);
        {
            let archive = Archive::open_with_key(&path, &key).unwrap();
            assert_eq!(
                archive
                    .add_statuses(std::slice::from_ref(&row), 1000)
                    .unwrap(),
                1
            );
        }
        let archive = Archive::open_with_key(&path, &key).unwrap();
        assert_eq!(archive.statuses(1001).unwrap(), vec![row.clone()]);
        assert!(archive.chat(PEER).unwrap().is_none());
        assert!(archive.chat("status@broadcast").unwrap().is_none());
        // Hidden the moment it expires, gone once swept.
        assert!(archive.statuses(1000 + LIFETIME).unwrap().is_empty());
        assert_eq!(archive.expire_statuses(1000 + LIFETIME).unwrap(), 1);
        assert_eq!(archive.expire_statuses(1000 + LIFETIME).unwrap(), 0);
    }

    #[test]
    fn a_repeated_delivery_changes_nothing() {
        let archive = Archive::in_memory().unwrap();
        let first = record("post", 1000);
        let mut again = first.clone();
        again.name = Some("Someone else".into());
        again.raw = b"other".to_vec();
        assert_eq!(
            archive
                .add_statuses(std::slice::from_ref(&first), 1000)
                .unwrap(),
            1
        );
        assert_eq!(archive.add_statuses(&[again], 1001).unwrap(), 0);
        assert_eq!(archive.statuses(1001).unwrap(), vec![first]);
    }

    #[test]
    fn expired_far_future_oversized_and_anonymous_updates_are_refused() {
        let archive = Archive::in_memory().unwrap();
        let now = 100_000;
        let mut huge = record("huge", now);
        huge.raw = vec![0; RAW_LIMIT + 1];
        let mut anonymous = record("anonymous", now);
        anonymous.sender.clear();
        let rows = [
            record("expired", now - LIFETIME),
            record("future", now + CLOCK_SKEW + 1),
            huge,
            anonymous,
            record("skewed", now + 60),
        ];
        assert_eq!(archive.add_statuses(&rows, now).unwrap(), 1);
        let kept = archive.statuses(now).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, "skewed");
    }

    #[test]
    fn a_deletion_wins_over_late_delivery_even_across_identities() {
        let archive = Archive::in_memory().unwrap();
        let lid = "123456789@lid";
        let mut row = record("post", 1000);
        row.sender = lid.into();
        archive.add_statuses(&[row.clone()], 1000).unwrap();
        assert!(archive.revoke_status(lid, "post", 1000 + LIFETIME).unwrap());
        assert!(!archive.revoke_status(lid, "post", 1000 + LIFETIME).unwrap());
        // The deletion is only for that author's update.
        let mut other = record("post", 1000);
        other.sender = "15550003333@s.whatsapp.net".into();
        assert_eq!(archive.add_statuses(&[other.clone()], 1001).unwrap(), 1);
        // Learned to be the same person, the deletion follows them.
        assert!(archive.remap_status_identity(lid, PEER).unwrap());
        assert!(!archive.remap_status_identity(PEER, PEER).unwrap());
        assert_eq!(
            archive.add_statuses(&[record("post", 1000)], 1001).unwrap(),
            0
        );
        assert_eq!(archive.statuses(1001).unwrap(), vec![other]);
        archive.clear().unwrap();
        assert!(archive.statuses(1001).unwrap().is_empty());
        assert_eq!(
            archive.add_statuses(&[record("post", 1000)], 1001).unwrap(),
            1
        );
    }

    #[test]
    fn an_update_under_both_ids_is_kept_once_when_they_meet() {
        let archive = Archive::in_memory().unwrap();
        let lid = "123456789@lid";
        let mut row = record("post", 1000);
        row.sender = lid.into();
        archive
            .add_statuses(&[row, record("post", 1000)], 1000)
            .unwrap();
        assert!(archive.remap_status_identity(lid, PEER).unwrap());
        assert_eq!(archive.statuses(1001).unwrap(), vec![record("post", 1000)]);
    }

    #[test]
    fn one_contact_cannot_push_out_the_others_or_our_own() {
        let archive = Archive::in_memory().unwrap();
        let mut own = record("mine", 1000);
        own.sender = "15550009999@s.whatsapp.net".into();
        own.own = true;
        let mut quiet = record("quiet", 1000);
        quiet.sender = "15550004444@s.whatsapp.net".into();
        let flood: Vec<_> = (0..PER_SENDER + 10)
            .map(|index| record(&format!("flood-{index}"), 1001 + index as i64))
            .collect();
        archive
            .add_statuses(&[own.clone(), quiet.clone()], 1000)
            .unwrap();
        archive.add_statuses(&flood, 2000).unwrap();
        let kept = archive.statuses(2000).unwrap();
        assert_eq!(
            kept.iter().filter(|row| row.sender == PEER).count(),
            PER_SENDER
        );
        assert!(kept.contains(&own) && kept.contains(&quiet));
        // The flood keeps its newest.
        assert!(
            kept.iter()
                .any(|row| row.id == format!("flood-{}", PER_SENDER + 9))
        );
        assert!(!kept.iter().any(|row| row.id == "flood-0"));
    }

    #[test]
    fn our_posts_audience_lasts_as_long_as_the_post() {
        let archive = Archive::in_memory().unwrap();
        let mut own = record("mine", 1000);
        own.own = true;
        archive.add_statuses(&[own], 1000).unwrap();
        let people = vec!["1@s.whatsapp.net".to_owned(), "2@s.whatsapp.net".to_owned()];
        archive.keep_status_audience("mine", &people).unwrap();
        assert_eq!(archive.status_audience("mine").unwrap(), Some(people));
        assert_eq!(archive.status_audience("other").unwrap(), None);
        archive
            .revoke_status("9@s.whatsapp.net", "mine", 5000)
            .unwrap();
        assert!(
            archive.status_audience("mine").unwrap().is_some(),
            "only its author deletes it"
        );
        archive.expire_statuses(1000 + LIFETIME).unwrap();
        assert_eq!(archive.status_audience("mine").unwrap(), None);
    }

    #[test]
    fn our_posts_viewers_are_kept_first_view_once_and_go_with_the_post() {
        let archive = Archive::in_memory().unwrap();
        let lid = "123456789@lid";
        let mut own = record("mine", 1000);
        own.own = true;
        archive
            .add_statuses(&[own, record("theirs", 1000)], 1000)
            .unwrap();
        assert!(archive.add_status_viewer("mine", lid, 1100).unwrap());
        assert!(
            archive
                .add_status_viewer("mine", "2@s.whatsapp.net", 1200)
                .unwrap()
        );
        assert!(
            !archive.add_status_viewer("mine", lid, 1300).unwrap(),
            "a repeat keeps the first view"
        );
        assert!(
            !archive.add_status_viewer("theirs", lid, 1100).unwrap(),
            "only our own updates have viewers"
        );
        assert!(!archive.add_status_viewer("gone", lid, 1100).unwrap());
        archive.remap_status_identity(lid, PEER).unwrap();
        assert_eq!(
            archive.status_viewers().unwrap(),
            vec![
                ("mine".to_owned(), "2@s.whatsapp.net".to_owned(), 1200),
                ("mine".to_owned(), PEER.to_owned(), 1100),
            ]
        );
        archive.expire_statuses(1000 + LIFETIME).unwrap();
        assert!(archive.status_viewers().unwrap().is_empty());
    }

    #[test]
    fn a_mute_outlives_updates_and_an_older_change_never_undoes_a_newer_one() {
        let archive = Archive::in_memory().unwrap();
        let lid = "123456789@lid";
        assert!(archive.set_status_mute(PEER, true, 2000).unwrap());
        assert!(
            !archive.set_status_mute(PEER, false, 1000).unwrap(),
            "a replayed older unmute"
        );
        assert_eq!(archive.status_mutes().unwrap(), vec![PEER.to_owned()]);
        archive.set_status_mute(lid, false, 3000).unwrap();
        archive.remap_status_identity(lid, PEER).unwrap();
        assert!(
            archive.status_mutes().unwrap().is_empty(),
            "the newer change, under either id, wins"
        );
        archive.set_status_mute(lid, true, 500).unwrap();
        archive.remap_status_identity(lid, PEER).unwrap();
        assert!(archive.status_mutes().unwrap().is_empty());
        archive.expire_statuses(i64::MAX / 2).unwrap();
        archive.set_status_mute(PEER, true, 4000).unwrap();
        archive.expire_statuses(i64::MAX / 2).unwrap();
        assert_eq!(archive.status_mutes().unwrap(), vec![PEER.to_owned()]);
    }

    #[test]
    fn a_view_is_kept_for_others_updates_only_and_goes_with_them() {
        let archive = Archive::in_memory().unwrap();
        let lid = "123456789@lid";
        let mut own = record("mine", 1000);
        own.own = true;
        let mut hidden = record("hidden", 1000);
        hidden.sender = lid.into();
        archive
            .add_statuses(&[own, record("post", 1000), hidden], 1000)
            .unwrap();
        assert!(!archive.see_status(Some(PEER), "mine").unwrap());
        assert!(!archive.see_status(Some(PEER), "gone").unwrap());
        assert!(archive.see_status(Some(PEER), "post").unwrap());
        assert!(!archive.see_status(None, "post").unwrap(), "seen once");
        let seen = |archive: &Archive| -> Vec<String> {
            let mut ids: Vec<_> = archive
                .statuses(1001)
                .unwrap()
                .into_iter()
                .filter(|row| row.seen)
                .map(|row| row.id)
                .collect();
            ids.sort();
            ids
        };
        assert_eq!(seen(&archive), ["post"]);
        // Unnamed author: whoever posted that id, never ourselves.
        assert!(archive.see_status(None, "hidden").unwrap());
        // The view follows its author to their phone number.
        assert!(archive.remap_status_identity(lid, PEER).unwrap());
        assert_eq!(seen(&archive), ["hidden", "post"]);
        // Deleted or expired, the view goes with the update.
        archive.revoke_status(PEER, "post", 5000).unwrap();
        archive.expire_statuses(1000 + LIFETIME).unwrap();
        let views: i64 = archive
            .connection
            .query_row("SELECT COUNT(*) FROM status_seen", [], |row| row.get(0))
            .unwrap();
        assert_eq!(views, 0);
    }

    #[test]
    fn one_contacts_deletions_cannot_forget_anyone_elses() {
        let archive = Archive::in_memory().unwrap();
        let other = "15550004444@s.whatsapp.net";
        archive.revoke_status(other, "theirs", 5000).unwrap();
        for index in 0..REVOKE_PER_SENDER + 10 {
            archive
                .revoke_status(PEER, &format!("gone-{index}"), 5000)
                .unwrap();
        }
        let mut late = record("theirs", 1000);
        late.sender = other.into();
        assert_eq!(archive.add_statuses(&[late], 1000).unwrap(), 0);
        let count: i64 = archive
            .connection
            .query_row(
                "SELECT COUNT(*) FROM status_revocations WHERE sender = ?1",
                [PEER],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, REVOKE_PER_SENDER as i64);
    }
}
