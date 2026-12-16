//! The Status tab: the updates of the last day in the list pane, and the one
//! being viewed beside it. Opening one is what sends its author a read
//! receipt (see `Action::OpenStatus`); the list and the download send none.

use std::collections::HashSet;

use egui::{Align2, Color32, Frame, Key, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::{gettext, ngettext};
use crate::model::{Action, Content, Dialog, MediaState};
use crate::status::{Audience, AudienceMode, Compose, Item, SHOWN_FOR, Step};
use crate::theme::{self, Icon};

use super::widgets;

/// The updates the window may show at `now`, newest first: our own, and
/// those of contacts who are neither blocked nor in a locked chat. Nobody
/// else's until the blocklist is known, since someone blocked after their
/// update arrived could not be told apart.
pub fn shown(app: &App, now: i64) -> Vec<&Item> {
    let known = app.blocklist.ids.is_some();
    let locked: HashSet<&str> = app
        .chats
        .iter()
        .filter(|chat| chat.locked)
        .map(|chat| chat.id.as_str())
        .collect();
    app.statuses
        .iter()
        .filter(|item| item.alive(now))
        .filter(|item| {
            item.own
                || (known
                    && !app.blocklist.contains(&item.sender)
                    && !locked.contains(item.sender.as_str()))
        })
        .collect()
}

/// What stepping on from `sender`'s update walks through: the updates shown,
/// among the muted, or among the rest, whichever `sender` is in.
pub fn walkable<'a>(app: &'a App, now: i64, sender: &str) -> Vec<&'a Item> {
    let muted = app.status_mutes.contains(sender);
    shown(app, now)
        .into_iter()
        .filter(|item| item.own || app.status_mutes.contains(&item.sender) == muted)
        .collect()
}

/// One author's live updates, newest first.
pub struct Author<'a> {
    pub sender: &'a str,
    pub updates: Vec<&'a Item>,
}

impl Author<'_> {
    /// Whether any of their updates is still unseen.
    pub fn unseen(&self) -> bool {
        self.updates.iter().any(|item| !item.seen)
    }
}

/// Groups `items` (newest first) by author, in `order` (see
/// `status::walk`), and authors it does not name after them by each one's
/// newest update. Our own updates are left out: they head the list on their
/// own.
pub fn authors<'a>(items: &[&'a Item], order: &[String]) -> Vec<Author<'a>> {
    let mut authors: Vec<Author<'a>> = Vec::new();
    for item in items.iter().filter(|item| !item.own) {
        match authors
            .iter_mut()
            .find(|author| author.sender == item.sender)
        {
            Some(author) => author.updates.push(item),
            None => authors.push(Author {
                sender: &item.sender,
                updates: vec![item],
            }),
        }
    }
    // Stable: those `order` does not name keep their newest-first order.
    authors.sort_by_key(|author| {
        order
            .iter()
            .position(|sender| sender == author.sender)
            .unwrap_or(usize::MAX)
    });
    authors
}

/// The order the viewer walks: our own updates alone, or every contact's,
/// author by author in `order`, each one's oldest first.
pub fn sequence<'a>(items: &[&'a Item], own: bool, order: &[String]) -> Vec<&'a Item> {
    if own {
        return items
            .iter()
            .rev()
            .filter(|item| item.own)
            .copied()
            .collect();
    }
    authors(items, order)
        .into_iter()
        .flat_map(|author| author.updates.into_iter().rev())
        .collect()
}

/// An update's key: its author and id.
pub type UpdateKey = (String, String);

/// Where the open update sits: its author's place in the bars, and the
/// updates before and after it.
#[derive(Debug, PartialEq)]
pub struct Place {
    /// Its index among its author's updates, oldest first.
    pub position: usize,
    /// How many updates its author has.
    pub count: usize,
    pub previous: Option<UpdateKey>,
    pub next: Option<UpdateKey>,
}

/// Finds `sender`'s update `id` among `items` and what is around it, walking
/// contacts in `authors`. `None` once it is gone: expired, deleted, or its
/// author blocked or locked.
pub fn locate(items: &[&Item], sender: &str, id: &str, authors: &[String]) -> Option<Place> {
    let current = items
        .iter()
        .find(|item| item.sender == sender && item.id == id)?;
    let order = sequence(items, current.own, authors);
    let index = order
        .iter()
        .position(|item| item.sender == sender && item.id == id)?;
    let key = |item: &&Item| (item.sender.clone(), item.id.clone());
    let theirs: Vec<_> = order.iter().filter(|item| item.sender == sender).collect();
    Some(Place {
        position: theirs.iter().position(|item| item.id == id)?,
        count: theirs.len(),
        previous: index.checked_sub(1).map(|at| key(&order[at])),
        next: order.get(index + 1).map(key),
    })
}

/// Stable id of an author's row, for tests and the demo.
pub fn row_id(sender: &str) -> egui::Id {
    egui::Id::new(("status-row", sender))
}

/// What one row draws, gathered before drawing: pictures need the app
/// mutably.
struct Row {
    id: egui::Id,
    /// The update a click opens: the author's oldest unseen, else oldest.
    first: Option<String>,
    sender: String,
    name: String,
    detail: String,
    /// Whether each update is seen, oldest first: one arc each.
    seen: Vec<bool>,
    picture: Option<std::path::PathBuf>,
}

/// A contact's row before drawing: who, the name their update came with,
/// whether each update is seen (oldest first), their newest post time, and
/// the update a click opens.
type Gathered = (String, Option<String>, Vec<bool>, i64, String);

/// The list pane under the Status header: our own updates first, then each
/// contact with live updates, newest first.
pub fn list(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let now = crate::util::now();
    let me = app.me.clone().unwrap_or_default();
    let (mine, others) = {
        let items = shown(app, now);
        let own: Vec<(i64, String)> = items
            .iter()
            .filter(|item| item.own)
            .map(|item| (item.timestamp, item.id.clone()))
            .collect();
        let order = crate::status::walk(items.iter().copied());
        let others: Vec<Gathered> = authors(&items, &order)
            .into_iter()
            .map(|author| {
                let newest = author.updates[0];
                let oldest_first = author.updates.iter().copied().rev();
                let first = oldest_first
                    .clone()
                    .find(|item| !item.seen)
                    .unwrap_or(author.updates[author.updates.len() - 1]);
                (
                    author.sender.to_owned(),
                    newest.name.clone(),
                    oldest_first.map(|item| item.seen).collect(),
                    newest.timestamp,
                    first.id.clone(),
                )
            })
            .collect();
        (own, others)
    };
    let own_row = Row {
        id: row_id(&me),
        first: mine.last().map(|(_, id)| id.clone()),
        name: gettext(locale, "My status").into_owned(),
        detail: match mine.first() {
            Some((newest, _)) => crate::util::chat_stamp(locale, *newest),
            None => gettext(locale, "No updates").into_owned(),
        },
        seen: vec![false; mine.len()],
        picture: app.avatar(&me),
        sender: me,
    };
    let rows: Vec<Row> = others
        .into_iter()
        .map(|(sender, hint, seen, newest, first)| Row {
            id: row_id(&sender),
            first: Some(first),
            name: app.display_name_or(&sender, hint.as_deref()),
            detail: crate::util::chat_stamp(locale, newest),
            seen,
            picture: app.avatar(&sender),
            sender,
        })
        .collect();
    // Unseen first, then those watched in full, as WhatsApp lists them, and
    // the muted last, their rings drawn as seen.
    let (mut muted, rows): (Vec<Row>, Vec<Row>) = rows
        .into_iter()
        .partition(|row| app.status_mutes.contains(&row.sender));
    for row in &mut muted {
        row.seen.fill(true);
    }
    let (recent, viewed): (Vec<Row>, Vec<Row>) = rows
        .into_iter()
        .partition(|row| row.seen.iter().any(|seen| !seen));
    let open = app.status_view.as_ref().map(|view| view.sender.clone());
    let mut clicked = None;
    let mut muting = None;
    egui::ScrollArea::vertical()
        .id_salt("status-list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut draw = |ui: &mut egui::Ui, entry: &Row, mute: Option<bool>| {
                let selected = open.as_deref() == Some(entry.sender.as_str());
                let response = row(ui, &palette, entry, selected);
                if response.clicked() {
                    clicked = entry.first.clone().map(|id| (entry.sender.clone(), id));
                }
                // Everyone's but ours mutes from a right-click.
                let Some(muted) = mute else { return };
                egui::Popup::context_menu(&response)
                    .frame(widgets::menu_frame(&palette))
                    .show(|ui| {
                        let (icon, label) = mute_label(locale, muted);
                        if widgets::menu_item(ui, &palette, Some(icon), &label) {
                            muting = Some((entry.sender.clone(), !muted));
                            ui.close();
                        }
                    });
            };
            draw(ui, &own_row, None);
            if !recent.is_empty() || viewed.is_empty() {
                section(ui, &palette, &gettext(locale, "Recent"));
            }
            if recent.is_empty() && viewed.is_empty() && muted.is_empty() {
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    crate::theme::text(
                        ui,
                        gettext(locale, "No updates from your contacts"),
                        crate::theme::regular(13.0),
                        palette.secondary,
                    );
                });
            }
            for entry in &recent {
                draw(ui, entry, Some(false));
            }
            if !viewed.is_empty() {
                section(ui, &palette, &gettext(locale, "Viewed"));
            }
            for entry in &viewed {
                draw(ui, entry, Some(false));
            }
            if !muted.is_empty() {
                section(ui, &palette, &gettext(locale, "Muted"));
            }
            for entry in &muted {
                draw(ui, entry, Some(true));
            }
            ui.add_space(12.0);
        });
    if let Some((sender, id)) = clicked {
        app.actions.push(Action::OpenStatus { sender, id });
    }
    if let Some((sender, muted)) = muting {
        app.actions.push(Action::MuteStatus { sender, muted });
    }
}

/// What muting someone's updates is called, and its icon, while they are
/// `muted` or not.
fn mute_label(locale: crate::i18n::Locale, muted: bool) -> (Icon, std::borrow::Cow<'static, str>) {
    if muted {
        (Icon::Bell, gettext(locale, "Unmute updates"))
    } else {
        (Icon::BellOff, gettext(locale, "Mute updates"))
    }
}

/// A section's label, as the Calls tab draws its own.
fn section(ui: &mut egui::Ui, palette: &crate::theme::Palette, label: &str) {
    ui.add_space(10.0);
    Frame::new()
        .inner_margin(Margin {
            left: 16,
            right: 14,
            top: 4,
            bottom: 6,
        })
        .show(ui, |ui| {
            crate::theme::text(ui, label, crate::theme::medium(13.0), palette.accent);
        });
}

/// One row: the picture inside a ring of one arc per update, the name, and
/// when the newest was posted. A row with nothing to open takes no clicks.
fn row(
    ui: &mut egui::Ui,
    palette: &crate::theme::Palette,
    row: &Row,
    selected: bool,
) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), crate::theme::ROW_HEIGHT),
        Sense::hover(),
    );
    let opens = row.first.is_some();
    let mut response = ui.interact(
        rect,
        row.id,
        if opens {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if opens {
        response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        theme::reveal_focus(&response);
    }
    let updates = row.seen.len();
    let spoken = if updates == 0 {
        format!("{}, {}", row.name, row.detail)
    } else {
        format!(
            "{}, {} {}, {}",
            row.name,
            updates,
            if updates == 1 { "update" } else { "updates" },
            row.detail
        )
    };
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            spoken.as_str(),
        )
    });
    if !ui.is_rect_visible(rect) {
        return response;
    }
    if selected {
        widgets::row_highlight(ui, palette, rect, palette.surface_active);
    } else if response.hovered() && opens {
        widgets::row_highlight(ui, palette, rect, palette.surface_hover);
    }
    let center = pos2(rect.left() + 38.0, rect.center().y);
    // The ring takes the avatar's outer edge, so the row keeps its size.
    widgets::paint_avatar(
        ui,
        palette,
        Rect::from_center_size(center, Vec2::splat(AVATAR)),
        &row.name,
        &row.sender,
        row.picture.as_deref(),
    );
    if updates > 0 {
        paint_ring(
            ui.painter(),
            center,
            RING_RADIUS,
            &row.seen,
            palette.accent,
            palette.secondary.gamma_multiply(0.55),
        );
    }
    let left = rect.left() + 76.0;
    let right = rect.right() - 14.0;
    let name = widgets::line(
        ui,
        &row.name,
        crate::theme::medium(14.5),
        palette.text,
        (right - left).max(0.0),
        1,
    );
    name.paint(ui, pos2(left, rect.top() + 14.0), palette.text);
    let detail = widgets::line(
        ui,
        &row.detail,
        crate::theme::regular(13.0),
        palette.secondary,
        (right - left).max(0.0),
        1,
    );
    detail.paint(ui, pos2(left, rect.top() + 38.0), palette.secondary);
    response
}

/// The picture inside the ring, smaller than a chat row's 48 points.
const AVATAR: f32 = 42.0;
/// Where the ring runs: clear of the picture, inside the chat row's 48.
const RING_RADIUS: f32 = 24.5;
/// More arcs than this would leave gaps too small to see.
const RING_SEGMENTS: usize = 24;

/// A ring around `center` of one arc per update, oldest first from the
/// top: `fresh` while unseen, `old` once seen. Past `RING_SEGMENTS` updates
/// it shows the newest.
fn paint_ring(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    seen: &[bool],
    fresh: egui::Color32,
    old: egui::Color32,
) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let seen = &seen[seen.len().saturating_sub(RING_SEGMENTS)..];
    let stroke = |seen: bool| egui::Stroke::new(2.5, if seen { old } else { fresh });
    let count = seen.len();
    if count <= 1 {
        painter.circle_stroke(center, radius, stroke(seen.first() == Some(&true)));
        return;
    }
    let span = TAU / count as f32;
    let gap = (span * 0.3).min(0.14);
    let sweep = span - gap;
    let steps = ((sweep * radius / 2.0).ceil() as usize).max(2);
    for (index, &seen) in seen.iter().enumerate() {
        let start = -FRAC_PI_2 + index as f32 * span + gap / 2.0;
        let points = (0..=steps)
            .map(|step| {
                let angle = start + sweep * step as f32 / steps as f32;
                center + radius * egui::vec2(angle.cos(), angle.sin())
            })
            .collect();
        painter.add(egui::Shape::line(points, stroke(seen)));
    }
}

/// The main pane beside the list: the open update, or a note.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if app.status_compose.is_some() {
        compose(app, ui);
        return;
    }
    let Some(viewing) = app.status_view.clone() else {
        empty(app, ui);
        return;
    };
    let now = crate::util::now();
    let found = {
        let items = walkable(app, now, &viewing.sender);
        locate(&items, &viewing.sender, &viewing.id, &viewing.authors).and_then(|place| {
            items
                .iter()
                .find(|item| item.sender == viewing.sender && item.id == viewing.id)
                .map(|item| ((*item).clone(), place))
        })
    };
    // Gone while open (expired, deleted, its author blocked or locked).
    let Some((item, place)) = found else {
        app.actions.push(Action::CloseStatus);
        empty(app, ui);
        return;
    };
    viewer(app, ui, &item, &place, &viewing);
}

/// The dialog listing who has seen our update `id`, the latest first.
/// Settings > Privacy > Status: who sees our updates, as the phone's own
/// setting, which new posts start from.
pub fn privacy(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let height = ui.ctx().content_rect().height();
    ui.set_height(
        (height * 0.8)
            .clamp(280.0, 640.0)
            .min((height - 48.0).max(1.0)),
    );
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Status privacy"),
            theme::semibold(18.0),
            palette.text,
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    ui.add_space(8.0);
    let Some(mut edit) = app.status_privacy_edit.take() else {
        app.actions.push(Action::CloseDialog);
        return;
    };
    let saved = saved_list(app);
    let area = ui.available_rect_before_wrap();
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                area.min,
                pos2(area.right(), area.bottom() - 52.0),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    body.add_enabled_ui(!edit.saving && app.is_connected(), |body| {
        audience_picker(
            app,
            body,
            &saved,
            &mut edit.audience,
            &mut edit.search,
            &gettext(
                locale,
                "Who sees your status updates. Changes here also change it on your phone.",
            ),
        );
    });
    let (summary, _) = audience_summary(app, &saved, edit.audience.as_ref());
    let summary = if app.is_connected() {
        summary
    } else {
        gettext(locale, "Connect to WhatsApp to change this").into_owned()
    };
    let ready = app.is_connected()
        && !edit.saving
        && edit
            .audience
            .as_ref()
            .is_some_and(crate::status::privacy_complete)
        && edit.audience != app.status_privacy.clone().flatten();
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(area.left(), area.bottom() - 44.0),
                area.max,
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    theme::text(&mut row, summary, theme::regular(13.5), palette.secondary);
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |row| {
        if edit.saving {
            row.add(egui::Spinner::new());
            return;
        }
        let save = row.add_enabled_ui(ready, |row| {
            theme::pill_button(row, &palette, &gettext(locale, "Save"), true)
        });
        if save.inner.clicked() {
            app.actions.push(Action::SaveStatusPrivacy);
        }
    });
    ui.advance_cursor_after_rect(area);
    app.status_privacy_edit = Some(edit);
}

pub fn viewers(app: &mut App, ui: &mut egui::Ui, id: &str) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Seen by"),
            theme::semibold(18.0),
            palette.text,
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let Some(viewers) = app
        .statuses
        .iter()
        .find(|item| item.own && item.id == id)
        .map(|item| item.viewers.clone())
    else {
        // Deleted or expired while open.
        app.actions.push(Action::CloseDialog);
        return;
    };
    if viewers.is_empty() {
        ui.add_space(4.0);
        theme::paragraph(
            ui,
            gettext(
                locale,
                "No one yet. Views show here while WhatsVoid is linked, from people who have read receipts on.",
            ),
            theme::regular(13.0),
            palette.secondary,
        );
        return;
    }
    let height = widgets::dialog_scroll_height(ui);
    egui::ScrollArea::vertical()
        .id_salt(("status-viewers", id))
        .max_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (viewer, at) in &viewers {
                ui.add_space(6.0);
                let name = app.display_name(viewer);
                let picture = app.avatar(viewer);
                ui.horizontal(|ui| {
                    widgets::avatar(ui, &palette, &name, viewer, 34.0, picture.as_deref());
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        widgets::rich_text(ui, &name, theme::regular(14.0), palette.text);
                        theme::text(
                            ui,
                            crate::util::moment_stamp(locale, *at),
                            theme::regular(12.0),
                            palette.secondary,
                        );
                    });
                });
            }
            ui.add_space(8.0);
        });
}

/// The note shown with no update open: the chats' empty pane
/// (`conversation::empty`) at the same place and sizes, with the Status icon
/// in its disc.
fn empty(app: &App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let center = ui.max_rect().center() - vec2(0.0, 30.0);
    let disc = center - vec2(0.0, 60.0);
    ui.painter().circle_filled(disc, 36.0, palette.surface);
    // The glyph's share of the disc, as `theme::logo` draws the chats' one.
    let glyph = 72.0 * 0.674;
    Icon::Status
        .image(palette.dim, glyph)
        .paint_at(ui, Rect::from_center_size(disc, Vec2::splat(glyph)));
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        gettext(app.locale, "Status"),
        theme::bold(24.0),
        palette.text,
    );
    ui.painter().text(
        center + vec2(0.0, 30.0),
        Align2::CENTER_CENTER,
        gettext(app.locale, "Updates stay for 24 hours."),
        theme::regular(14.0),
        palette.secondary,
    );
}

/// The composer, in place of the viewer: the update being written, then who
/// it goes to. Nothing is posted before Post on that second step.
fn compose(app: &mut App, ui: &mut egui::Ui) {
    let Some(mut compose) = app.status_compose.clone() else {
        return;
    };
    let mut actions = Vec::new();
    match compose.step {
        Step::Write => write(app, ui, &mut compose, &mut actions),
        Step::Audience => choose_audience(app, ui, &mut compose, &mut actions),
    }
    // What the view edits; `posting` belongs to the app.
    if let Some(open) = app.status_compose.as_mut() {
        open.draft = compose.draft;
        open.step = compose.step;
        open.audience = compose.audience;
        open.search = compose.search;
    }
    app.actions.extend(actions);
}

/// The composer's top row: an optional Back, a title and Close.
fn compose_header(
    ui: &mut egui::Ui,
    pane: Rect,
    title: &str,
    ink: Color32,
    back: bool,
    locale: crate::i18n::Locale,
    actions: &mut Vec<Action>,
) -> (f32, bool) {
    let room = super::caption_room(ui.ctx(), pane, 240.0);
    let top = pane.top() + room.top + 12.0;
    let left = pane.left() + 16.0 + room.left;
    let right = pane.right() - 16.0 - room.right;
    let mut went_back = false;
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(pos2(left, top), pos2(right, top + 36.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    if back {
        went_back = theme::icon_button(
            &mut row,
            Icon::ArrowLeft,
            18.0,
            ink,
            ink,
            &gettext(locale, "Back"),
        )
        .clicked();
    }
    row.add_space(6.0);
    theme::text(&mut row, title, theme::semibold(16.0), ink);
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |row| {
        if theme::icon_button(row, Icon::X, 18.0, ink, ink, &gettext(locale, "Close")).clicked() {
            actions.push(Action::CloseCompose);
        }
    });
    (top + 48.0, went_back)
}

/// The first step: text on a coloured background, or a photo or video with a
/// caption.
fn write(app: &App, ui: &mut egui::Ui, compose: &mut Compose, actions: &mut Vec<Action>) {
    let locale = app.locale;
    let pane = ui.available_rect_before_wrap();
    let media = compose.draft.media.clone();
    // A photo or video sits on the theme's colours; text on its own colour,
    // in white, as it will be shown.
    let (fill, ink) = if media.is_some() {
        (app.palette.chat, app.palette.text)
    } else {
        (background(compose.draft.background), INK)
    };
    ui.painter().rect_filled(pane, 0.0, fill);
    let (top, _) = compose_header(
        ui,
        pane,
        &gettext(locale, "New status"),
        ink,
        false,
        locale,
        actions,
    );
    let width = (pane.width() - 48.0).clamp(120.0, 520.0);
    let footer = pane.bottom() - 64.0;
    let text_id = egui::Id::new("status-compose-text");

    match &media {
        None => {
            // The text sits in the middle at the size it will be shown in,
            // shrinking as it grows; past the smallest size it scrolls.
            let area = Rect::from_min_max(
                pos2(pane.center().x - width / 2.0, top + 12.0),
                pos2(pane.center().x + width / 2.0, footer - 12.0),
            );
            let size = text_size(ui, &compose.draft.text, width, area.height());
            let font = theme::regular(size);
            let height = ui
                .fonts_mut(|fonts| {
                    fonts.layout(compose.draft.text.clone(), font.clone(), ink, width)
                })
                .size()
                .y;
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            child.add_space(((area.height() - height) / 2.0 - 4.0).max(0.0));
            let response = egui::ScrollArea::vertical()
                .id_salt("status-compose-scroll")
                .max_height(area.height())
                .auto_shrink([false, true])
                .show(&mut child, |child| {
                    child.add(
                        egui::TextEdit::multiline(&mut compose.draft.text)
                            .id(text_id)
                            .font(font)
                            .text_color(ink)
                            .frame(egui::Frame::NONE)
                            .margin(Margin::ZERO)
                            .horizontal_align(egui::Align::Center)
                            .desired_width(width)
                            .desired_rows(1)
                            .hint_text(
                                egui::RichText::new(gettext(locale, "Type a status"))
                                    .color(ink.gamma_multiply(0.6)),
                            ),
                    )
                })
                .inner;
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
        }
        Some(path) => {
            let area = Rect::from_min_max(
                pos2(pane.left() + 24.0, top),
                pos2(pane.right() - 24.0, footer - 56.0),
            );
            let video = path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("mp4"));
            if area.is_positive() {
                if video {
                    let spot =
                        Rect::from_center_size(area.center() - vec2(0.0, 16.0), Vec2::splat(56.0));
                    theme::paint_icon(ui, Icon::Video, spot, 48.0, ink.gamma_multiply(0.8));
                    let name = path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let line = widgets::line(ui, &name, theme::regular(14.0), ink, area.width(), 1);
                    line.paint(
                        ui,
                        pos2(area.center().x - line.size().x / 2.0, spot.bottom() + 12.0),
                        ink,
                    );
                } else {
                    let image = egui::Image::new(format!("file://{}", path.display()));
                    if let Ok(egui::load::TexturePoll::Ready { texture }) =
                        image.load_for_size(ui.ctx(), area.size())
                    {
                        let scale =
                            (area.width() / texture.size.x).min(area.height() / texture.size.y);
                        image.paint_at(
                            ui,
                            Rect::from_center_size(area.center(), texture.size * scale),
                        );
                    } else {
                        ui.put(
                            Rect::from_center_size(area.center(), Vec2::splat(24.0)),
                            egui::Spinner::new().color(ink),
                        );
                    }
                }
            }
            let caption =
                Rect::from_center_size(pos2(pane.center().x, footer - 28.0), vec2(width, 36.0));
            ui.put(
                caption,
                egui::TextEdit::singleline(&mut compose.draft.text)
                    .id(text_id)
                    .font(theme::regular(15.0))
                    .desired_width(width)
                    .hint_text(gettext(locale, "Add a caption")),
            );
        }
    }

    // The footer: the photo or video, the backgrounds, and Next.
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(pane.left() + 16.0, footer),
                pos2(pane.right() - 16.0, pane.bottom() - 16.0),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    if media.is_some() {
        if theme::icon_button(
            &mut row,
            Icon::Trash,
            18.0,
            ink,
            ink,
            &gettext(locale, "Remove photo or video"),
        )
        .clicked()
        {
            compose.draft.media = None;
        }
    } else {
        if theme::icon_button(
            &mut row,
            Icon::Image,
            20.0,
            ink,
            ink,
            &gettext(locale, "Add a photo or video"),
        )
        .clicked()
        {
            actions.push(Action::PickStatusMedia);
        }
        row.add_space(8.0);
        for argb in crate::status::BACKGROUNDS {
            // Next keeps its room; in a narrow pane the last colours go.
            if row.available_width() < 28.0 + 96.0 {
                break;
            }
            let (spot, response) = row.allocate_exact_size(Vec2::splat(28.0), Sense::click());
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(gettext(locale, "Background"));
            row.painter()
                .circle_filled(spot.center(), 11.0, background(argb));
            if compose.draft.background == argb {
                row.painter()
                    .circle_stroke(spot.center(), 13.0, egui::Stroke::new(2.0, ink));
            }
            if response.clicked() {
                compose.draft.background = argb;
            }
        }
    }
    let unfinished = compose.unfinished();
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |row| {
        let next = row.add_enabled_ui(unfinished.is_none(), |row| {
            theme::pill_button(row, &app.palette, &gettext(locale, "Next"), true)
        });
        if next.inner.clicked() {
            compose.step = Step::Audience;
        }
        let count = compose.draft.text.chars().count();
        if count > crate::status::TEXT_LIMIT * 9 / 10 {
            row.add_space(10.0);
            theme::text(
                row,
                format!("{count}/{}", crate::status::TEXT_LIMIT),
                theme::regular(13.0),
                ink.gamma_multiply(0.8),
            );
        }
    });
}

/// The second step: who it goes to, chosen for this update alone, and Post.
fn choose_audience(
    app: &mut App,
    ui: &mut egui::Ui,
    compose: &mut Compose,
    actions: &mut Vec<Action>,
) {
    let palette = app.palette;
    let locale = app.locale;
    let pane = ui.available_rect_before_wrap();
    ui.painter().rect_filled(pane, 0.0, palette.surface);
    let (top, back) = compose_header(
        ui,
        pane,
        &gettext(locale, "Who sees this update"),
        palette.text,
        !compose.posting,
        locale,
        actions,
    );
    if back {
        compose.step = Step::Write;
    }
    let width = (pane.width() - 48.0).clamp(120.0, 520.0);
    let column = Rect::from_min_max(
        pos2(pane.center().x - width / 2.0, top),
        pos2(pane.center().x + width / 2.0, pane.bottom() - 72.0),
    );
    let saved = saved_list(app);
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(column)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    body.add_enabled_ui(!compose.posting, |body| {
        audience_picker(
            app,
            body,
            &saved,
            &mut compose.audience,
            &mut compose.search,
            &gettext(
                locale,
                "Only for this update. Your account's own setting stays as it is.",
            ),
        );
    });
    let (summary, reach) = audience_summary(app, &saved, compose.audience.as_ref());
    let known = app.blocklist.ids.is_some();
    let can_post = known && reach.is_some_and(|count| count > 0) && !compose.posting;
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(column.left(), pane.bottom() - 64.0),
                pos2(column.right(), pane.bottom() - 16.0),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    theme::text(&mut row, summary, theme::regular(13.5), palette.secondary);
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |row| {
        if compose.posting {
            row.add(egui::Spinner::new());
            theme::text(
                row,
                gettext(locale, "Posting…"),
                theme::regular(13.5),
                palette.secondary,
            );
            return;
        }
        let post = row.add_enabled_ui(can_post, |row| {
            theme::pill_button(row, &palette, &gettext(locale, "Post"), true)
        });
        if post.inner.clicked() {
            actions.push(Action::PublishStatus);
        }
    });
}

/// The saved contacts an update can go to, with their names, owned so each
/// row can fetch its picture.
fn saved_list(app: &App) -> Vec<(String, String)> {
    crate::status::saved_contacts(app.contacts.values(), app.me.as_deref(), |id| {
        app.blocklist.contains(id)
    })
    .into_iter()
    .map(|contact| (contact.id.clone(), app.display_name(&contact.id)))
    .collect()
}

/// Who updates go to: the three choices, `note` under them, and the saved
/// contacts to pick from for Except and Only. Shared by a post's own choice
/// and Settings > Privacy > Status.
pub fn audience_picker(
    app: &mut App,
    body: &mut egui::Ui,
    saved: &[(String, String)],
    audience: &mut Option<Audience>,
    search: &mut String,
    note: &str,
) {
    let palette = app.palette;
    let locale = app.locale;
    let width = body.available_width();
    let mode = audience.as_ref().map(|audience| audience.mode);
    for (choice, label) in [
        (AudienceMode::Contacts, gettext(locale, "My contacts")),
        (AudienceMode::Except, gettext(locale, "My contacts except…")),
        (AudienceMode::Only, gettext(locale, "Only share with…")),
    ] {
        let picked = mode == Some(choice);
        let (rect, response) =
            body.allocate_exact_size(vec2(body.available_width(), 40.0), Sense::click());
        theme::reveal_focus(&response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                body.is_enabled(),
                picked,
                label.as_ref(),
            )
        });
        if response.hovered() {
            widgets::row_highlight(body, &palette, rect, palette.surface_hover);
        }
        let check = Rect::from_center_size(
            pos2(rect.right() - 18.0, rect.center().y),
            Vec2::splat(20.0),
        );
        let toggled = widgets::round_check(
            body,
            &palette,
            check,
            &format!("audience-{choice:?}"),
            picked,
            body.is_enabled(),
            label.as_ref(),
        );
        let line = widgets::line(
            body,
            label.as_ref(),
            theme::medium(14.5),
            palette.text,
            rect.width() - 60.0,
            1,
        );
        line.paint(
            body,
            pos2(rect.left() + 8.0, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
            || toggled
        {
            match audience.as_mut() {
                Some(audience) => audience.mode = choice,
                None => *audience = Some(Audience::new(choice)),
            }
        }
    }
    body.add_space(4.0);
    theme::paragraph(body, note, theme::regular(12.5), palette.secondary);
    let Some(audience) = audience.as_mut() else {
        return;
    };
    if audience.mode == AudienceMode::Contacts {
        return;
    }
    body.add_space(12.0);
    widgets::search_field(
        body,
        &palette,
        egui::Id::new("status-audience-search"),
        search,
        &gettext(locale, "Search contacts"),
        width,
    );
    body.add_space(6.0);
    let needle = search.trim().to_lowercase();
    egui::ScrollArea::vertical()
        .id_salt("status-audience")
        .auto_shrink([false, false])
        .show(body, |body| {
            for (id, name) in saved {
                if !needle.is_empty()
                    && !name.to_lowercase().contains(&needle)
                    && !id.contains(&needle)
                {
                    continue;
                }
                let picked = audience.selected.contains(id);
                if audience_row(app, body, id, name, picked) {
                    if picked {
                        audience.selected.remove(id);
                    } else {
                        audience.selected.insert(id.clone());
                    }
                }
            }
        });
}

/// Who `audience` reaches, counted as the worker counts (exceptions leave
/// out contacts known only by privacy id), said in a line, and the count.
fn audience_summary(
    app: &App,
    saved: &[(String, String)],
    audience: Option<&Audience>,
) -> (String, Option<usize>) {
    let locale = app.locale;
    let reach = audience.map(|audience| {
        let ids = saved
            .iter()
            .map(|(id, _)| id.as_str())
            .filter(|id| audience.mode != AudienceMode::Except || !id.ends_with("@lid"));
        audience.recipients(ids).len()
    });
    let summary = match reach {
        _ if app.blocklist.ids.is_none() => {
            gettext(locale, "Waiting for your blocked contacts to load").into_owned()
        }
        None => gettext(locale, "Choose who sees it").into_owned(),
        Some(0) => gettext(locale, "Choose at least one contact").into_owned(),
        Some(1) => gettext(locale, "Goes to 1 contact").into_owned(),
        Some(count) => {
            gettext(locale, "Goes to {count} contacts").replace("{count}", &count.to_string())
        }
    };
    (summary, reach)
}

/// One saved contact with its check box; true when clicked.
fn audience_row(app: &mut App, ui: &mut egui::Ui, id: &str, name: &str, picked: bool) -> bool {
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), picked, name)
    });
    let mut toggled = false;
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let check = Rect::from_center_size(
            pos2(rect.right() - 18.0, rect.center().y),
            Vec2::splat(20.0),
        );
        toggled = widgets::round_check(ui, &palette, check, id, picked, ui.is_enabled(), name);
        let avatar =
            Rect::from_center_size(pos2(rect.left() + 23.0, rect.center().y), Vec2::splat(36.0));
        let picture = app.avatar(id);
        widgets::paint_avatar(ui, &palette, avatar, name, id, picture.as_deref());
        let line = widgets::line(
            ui,
            name,
            theme::medium(14.5),
            palette.text,
            rect.width() - 90.0,
            1,
        );
        line.paint(
            ui,
            pos2(rect.left() + 50.0, rect.center().y - line.size().y / 2.0),
            palette.text,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
        || toggled
}

/// What sits on an update: white, whatever its background.
const INK: Color32 = Color32::WHITE;
/// A text update's background when it names none: WhatsApp's own green.
const TEXT_BACKGROUND: Color32 = Color32::from_rgb(0x24, 0x5c, 0x4b);

/// A text update's background, opaque so the white text always reads.
/// The colours the viewer draws around an update. A text update keeps its
/// own colour with white on it, as the phone shows it; anything else follows
/// the theme.
#[derive(Clone, Copy)]
struct Chrome {
    backdrop: Color32,
    ink: Color32,
    /// Behind the buttons and notes that sit over the update.
    shade: Color32,
    shade_hover: Color32,
}

fn chrome(palette: &theme::Palette, item: &Item) -> Chrome {
    match &item.content {
        Content::Text { .. } => Chrome {
            backdrop: item.background.map_or(TEXT_BACKGROUND, background),
            ink: INK,
            shade: Color32::from_black_alpha(90),
            shade_hover: Color32::from_black_alpha(130),
        },
        _ => Chrome {
            backdrop: palette.chat,
            ink: palette.text,
            shade: palette.surface,
            shade_hover: palette.surface_hover,
        },
    }
}

fn background(argb: u32) -> Color32 {
    let [_, r, g, b] = argb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// One update across the main pane: progress bars and the author on top,
/// the update in the middle, its caption below. A click on its left part
/// goes back, elsewhere on; holding it pauses. Opening it sends nothing.
fn viewer(
    app: &mut App,
    ui: &mut egui::Ui,
    item: &Item,
    place: &Place,
    viewing: &crate::status::Viewing,
) {
    let locale = app.locale;
    let pane = ui.available_rect_before_wrap();
    let room = super::caption_room(ui.ctx(), pane, 240.0);
    let colours = chrome(&app.palette, item);
    let ink = colours.ink;
    ui.painter().rect_filled(pane, 0.0, colours.backdrop);
    let name = app.display_name_or(&item.sender, item.name.as_deref());
    let stamp = crate::util::chat_stamp(locale, item.timestamp);
    let picture = app.avatar(&item.sender);

    // A downloaded video plays in the shared player, which sets its pace;
    // everything else, including a video that could not download, is timed.
    let video_path = match &item.content {
        Content::Video { media, .. } => media.path.clone(),
        _ => None,
    };
    let key = crate::status::video_key(&item.sender, &item.id);
    let playback = video_path.as_ref().and_then(|_| {
        app.video.saw(&key);
        app.video.status(&key)
    });
    let mut started = viewing.started || playback.is_some();
    let progress = match (&video_path, &playback) {
        (Some(_), Some(playback)) => playback.fraction(),
        (Some(_), None) if started => 1.0,
        (Some(_), None) => 0.0,
        (None, _) => (viewing.shown / SHOWN_FOR).clamp(0.0, 1.0),
    };

    // Progress: one bar per update of this author, the open one filling.
    let top = pane.top() + room.top + 10.0;
    let left = pane.left() + 16.0 + room.left;
    let right = pane.right() - 16.0 - room.right;
    let gap = 4.0;
    let bar = ((right - left - gap * (place.count as f32 - 1.0)) / place.count as f32).max(1.0);
    for index in 0..place.count {
        let x = left + index as f32 * (bar + gap);
        let track = Rect::from_min_size(pos2(x, top), vec2(bar, 3.0));
        ui.painter()
            .rect_filled(track, 1.5, ink.gamma_multiply(0.35));
        let filled = match index.cmp(&place.position) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => progress,
            std::cmp::Ordering::Greater => 0.0,
        };
        if filled > 0.0 {
            let done = Rect::from_min_size(track.min, vec2(bar * filled, 3.0));
            ui.painter().rect_filled(done, 1.5, ink);
        }
    }

    // The author, and the buttons at the right.
    let row_top = top + 12.0;
    let avatar = Rect::from_min_size(pos2(left, row_top), Vec2::splat(36.0));
    widgets::paint_avatar(
        ui,
        &app.palette,
        avatar,
        &name,
        &item.sender,
        picture.as_deref(),
    );
    // Close, pause, sound for a video, and delete ours or mute theirs.
    let buttons = (3 + usize::from(video_path.is_some())) as f32 * 36.0;
    let text_left = avatar.right() + 10.0;
    let text_width = (right - buttons - 8.0 - text_left).max(0.0);
    widgets::line(ui, &name, theme::semibold(15.0), ink, text_width, 1).paint(
        ui,
        pos2(text_left, row_top),
        ink,
    );
    widgets::line(
        ui,
        &stamp,
        theme::regular(12.5),
        ink.gamma_multiply(0.75),
        text_width,
        1,
    )
    .paint(
        ui,
        pos2(text_left, row_top + 20.0),
        ink.gamma_multiply(0.75),
    );
    let mut actions = Vec::new();
    // The picture or video on screen downloads, and the next one with it so
    // stepping on does not wait.
    for (sender, id) in
        std::iter::once((item.sender.clone(), item.id.clone())).chain(place.next.clone())
    {
        let idle = app
            .statuses
            .iter()
            .find(|other| other.sender == sender && other.id == id)
            .and_then(Item::media)
            .is_some_and(|media| media.path.is_none() && media.state == MediaState::Idle);
        if idle {
            actions.push(Action::DownloadStatus { sender, id });
        }
    }
    let mut paused = viewing.paused;
    let mut controls = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                pos2(right - buttons, row_top),
                pos2(right, row_top + 36.0),
            ))
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    if theme::icon_button(
        &mut controls,
        Icon::X,
        18.0,
        ink,
        ink,
        &gettext(locale, "Close"),
    )
    .clicked()
    {
        actions.push(Action::CloseStatus);
    }
    if item.own {
        if theme::icon_button(
            &mut controls,
            Icon::Trash,
            18.0,
            ink,
            ink,
            &gettext(locale, "Delete"),
        )
        .clicked()
        {
            actions.push(Action::ShowDialog(Dialog::ConfirmDeleteStatus(
                item.id.clone(),
            )));
        }
    } else {
        let muted = app.status_mutes.contains(&item.sender);
        let (icon, tooltip) = mute_label(locale, muted);
        if theme::icon_button(&mut controls, icon, 18.0, ink, ink, &tooltip).clicked() {
            actions.push(Action::MuteStatus {
                sender: item.sender.clone(),
                muted: !muted,
            });
        }
    }
    let (icon, tooltip) = if paused {
        (Icon::Play, gettext(locale, "Play"))
    } else {
        (Icon::Pause, gettext(locale, "Pause"))
    };
    if theme::icon_button(&mut controls, icon, 18.0, ink, ink, &tooltip).clicked() {
        paused = !paused;
    }
    if video_path.is_some() {
        let (icon, tooltip) = if app.video.muted() {
            (Icon::VolumeX, gettext(locale, "Unmute"))
        } else {
            (Icon::Volume2, gettext(locale, "Mute"))
        };
        if theme::icon_button(&mut controls, icon, 18.0, ink, ink, &tooltip).clicked() {
            actions.push(Action::ToggleVideoSound);
        }
    }

    // Under it, who has seen ours, or a reply to theirs: a click lists them
    // or opens the author's chat with the update quoted.
    let footer = Rect::from_center_size(
        pos2(pane.center().x, pane.bottom() - 30.0),
        vec2(88.0, 32.0),
    );
    {
        let count = item.viewers.len();
        let (icon, label, spoken) = if item.own {
            let spoken = ngettext(
                locale,
                "Seen by {} person",
                "Seen by {} people",
                count as u32,
            )
            .replace("{}", &count.to_string());
            (Icon::Eye, count.to_string(), spoken)
        } else {
            let reply = gettext(locale, "Reply").into_owned();
            (Icon::Reply, reply.clone(), reply)
        };
        let label = ui
            .painter()
            .layout_no_wrap(label, theme::semibold(14.0), ink);
        let width = 18.0 + 6.0 + label.size().x;
        // Wide enough for a translated "Reply", as narrow as a count.
        let spot = Rect::from_center_size(
            footer.center(),
            vec2((width + 28.0).max(footer.width()), footer.height()),
        );
        let response = ui
            .interact(
                spot,
                egui::Id::new(("status-footer", &item.sender, &item.id)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&spoken);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), spoken.as_str())
        });
        theme::reveal_focus(&response);
        let shade = if response.hovered() {
            colours.shade_hover
        } else {
            colours.shade
        };
        ui.painter().rect_filled(spot, 16.0, shade);
        let start = spot.center().x - width / 2.0;
        theme::paint_icon(
            ui,
            icon,
            Rect::from_center_size(pos2(start + 9.0, spot.center().y), Vec2::splat(18.0)),
            18.0,
            ink,
        );
        ui.painter().galley(
            pos2(start + 24.0, spot.center().y - label.size().y / 2.0),
            label,
            ink,
        );
        if response.clicked() {
            actions.push(footer_action(item));
        }
    }

    // The update itself, which takes the clicks that step through.
    let content = Rect::from_min_max(
        pos2(pane.left(), row_top + 48.0),
        pos2(pane.right(), footer.top() - 8.0),
    );
    let response = ui
        .interact(content, egui::Id::new("status-viewer"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let spoken = gettext(locale, "Status from {name}, {position} of {count}")
        .replace("{name}", &name)
        .replace("{position}", &(place.position + 1).to_string())
        .replace("{count}", &place.count.to_string());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Other, ui.is_enabled(), spoken.as_str())
    });
    let frame = playback
        .as_ref()
        .and_then(|playback| playback.frame.as_ref());
    paint_content(ui, content, item, frame, locale, colours);
    for (key, icon, x) in [
        (&place.previous, Icon::ChevronLeft, content.left() + 28.0),
        (&place.next, Icon::ChevronRight, content.right() - 28.0),
    ] {
        if key.is_some() {
            let spot = Rect::from_center_size(pos2(x, content.center().y), Vec2::splat(36.0));
            ui.painter()
                .circle_filled(spot.center(), 18.0, colours.shade);
            theme::paint_icon(ui, icon, spot, 20.0, ink);
        }
    }

    // Stepping: a click's side, or the arrows; Space pauses.
    let mut step = 0i8;
    if response.clicked()
        && let Some(at) = response.interact_pointer_pos()
    {
        step = if at.x < content.left() + content.width() * 0.3 {
            -1
        } else {
            1
        };
    }
    if ui.memory(|memory| memory.focused().is_none()) {
        ui.input_mut(|input| {
            if super::keys::take_plain(input, Key::ArrowLeft) {
                step = -1;
            }
            if super::keys::take_plain(input, Key::ArrowRight) {
                step = 1;
            }
            if super::keys::take_plain(input, Key::Space) {
                paused = !paused;
            }
            if !item.own && super::keys::take_plain(input, Key::R) {
                actions.push(footer_action(item));
            }
        });
    }

    // The clock runs only while playing, drawn, not held and not waiting
    // for the picture. A frame arriving late (the window hidden, or the
    // machine asleep) adds a tenth of a second at most.
    // A dialog over it, such as confirming a deletion, holds it too.
    let held = response.is_pointer_button_down_on() || app.dialog.is_some();
    let waiting = item
        .media()
        .is_some_and(|media| media.path.is_none() && !matches!(media.state, MediaState::Failed(_)));
    let mut shown = viewing.shown;
    if let Some(path) = &video_path {
        // The player keeps the time: started once, then paused and resumed
        // with the viewer, and done when it lets the video go at its end.
        let play = |actions: &mut Vec<Action>| {
            actions.push(Action::PlayStatusVideo {
                sender: item.sender.clone(),
                id: item.id.clone(),
                path: path.clone(),
            });
        };
        match &playback {
            // Asked once: a video the player turns away, which goes to the
            // system player, is not asked for again on the next frame.
            None if !started => {
                play(&mut actions);
                started = true;
            }
            None if step == 0 => step = 1,
            Some(playback) if playback.state != crate::video::State::Loading => {
                let playing = playback.state == crate::video::State::Playing;
                if playing == (paused || held) {
                    play(&mut actions);
                }
            }
            _ => {}
        }
    } else if !paused && !held && !waiting {
        shown += ui.input(|input| input.unstable_dt).min(0.1);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }
    if step == 0 && shown >= SHOWN_FOR {
        step = 1;
    }
    let target = match step {
        -1 => place.previous.clone(),
        1 => place.next.clone(),
        _ => None,
    };
    match (step, target) {
        (0, _) => {}
        (_, Some((sender, id))) => actions.push(Action::OpenStatus { sender, id }),
        // Back from the first update starts it again; on from the last closes.
        (-1, None) => {
            shown = 0.0;
            if playback.is_some() {
                actions.push(Action::SeekVideo {
                    message: key.clone(),
                    fraction: 0.0,
                });
            }
        }
        (_, None) => actions.push(Action::CloseStatus),
    }
    if let Some(open) = app.status_view.as_mut() {
        open.shown = shown;
        open.paused = paused;
        open.started = started;
    }
    app.actions.extend(actions);
}

/// What the pill under an update does: list who has seen ours, or reply
/// to someone else's in their chat.
fn footer_action(item: &Item) -> Action {
    if item.own {
        Action::ShowDialog(Dialog::StatusViewers(item.id.clone()))
    } else {
        Action::ReplyStatus {
            sender: item.sender.clone(),
            id: item.id.clone(),
        }
    }
}

/// The update's own content inside `rect`: its text on its colour, its
/// picture (the arrived preview until the file is downloaded), or a voice
/// update's sign; a caption along the bottom.
/// The largest size a text update's words fit in at `width` and `height`,
/// shared by the editor and the viewer so a draft looks as it will be shown.
fn text_size(ui: &egui::Ui, text: &str, width: f32, height: f32) -> f32 {
    const SIZES: [f32; 5] = [26.0, 22.0, 19.0, 16.0, 14.0];
    let fits = |size: f32| {
        let galley =
            ui.fonts_mut(|fonts| fonts.layout(text.to_owned(), theme::regular(size), INK, width));
        galley.size().y <= height
    };
    SIZES
        .into_iter()
        .find(|&size| fits(size))
        .unwrap_or(SIZES[4])
}

fn paint_content(
    ui: &mut egui::Ui,
    rect: Rect,
    item: &Item,
    frame: Option<&egui::TextureHandle>,
    locale: crate::i18n::Locale,
    colours: Chrome,
) {
    let painter = ui.painter_at(rect);
    let ink = colours.ink;
    let (caption, media) = match &item.content {
        Content::Text { text, .. } => {
            let width = (rect.width() * 0.8).min(560.0);
            let size = text_size(ui, text, width, rect.height() - 48.0);
            let galley = painter.layout(text.clone(), theme::regular(size), ink, width);
            let at = rect.center() - galley.size() / 2.0;
            painter.galley(at, galley, ink);
            return;
        }
        Content::Image { caption, media, .. } | Content::Video { caption, media, .. } => {
            (caption.as_deref(), Some(media))
        }
        Content::Audio { .. } => {
            let center = rect.center();
            theme::paint_icon(
                ui,
                Icon::Mic,
                Rect::from_center_size(center - vec2(0.0, 16.0), Vec2::splat(48.0)),
                48.0,
                ink,
            );
            painter.text(
                center + vec2(0.0, 30.0),
                Align2::CENTER_CENTER,
                gettext(locale, "Voice update"),
                theme::regular(15.0),
                ink,
            );
            return;
        }
        _ => (None, None),
    };
    let caption = caption.filter(|text| !text.trim().is_empty());
    let band = if caption.is_some() { 64.0 } else { 0.0 };
    let space = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - band)).shrink(16.0);
    let picture = matches!(item.content, Content::Image { .. });
    let image = match (
        media.and_then(|media| media.path.as_deref()),
        &item.thumbnail,
    ) {
        (Some(path), _) if picture => Some(widgets::file_image(ui, path)),
        (_, Some(bytes)) => Some(egui::Image::new(super::conversation::thumbnail_uri(
            ui.ctx(),
            &format!("status-{}", item.sender),
            &item.id,
            bytes,
        ))),
        (_, None) => None,
    };
    // A playing video's frame, else the picture or its preview.
    let texture = match frame {
        Some(frame) => Some((frame.id(), frame.size_vec2())),
        None => image.and_then(|image| match image.load_for_size(ui.ctx(), space.size()) {
            Ok(egui::load::TexturePoll::Ready { texture }) => Some((texture.id, texture.size)),
            _ => None,
        }),
    };
    let drawn = texture.is_some_and(|(id, size)| {
        // Fit whole, scaled up from a small preview as needed.
        let size = size.max(Vec2::splat(1.0));
        let scale = (space.width() / size.x).min(space.height() / size.y);
        let fitted = Rect::from_center_size(space.center(), size * scale);
        painter.image(
            id,
            fitted,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        true
    });
    // Until the file is here: a spinner, or why it is not coming.
    let mark = pos2(space.center().x, space.bottom() - 18.0);
    match media.map(|media| (&media.path, &media.state)) {
        Some((None, MediaState::Failed(_))) => {
            let note = gettext(locale, "Could not download. Open it again to retry.");
            let galley = painter.layout_no_wrap(note.into_owned(), theme::regular(13.0), ink);
            let back = Rect::from_center_size(mark, galley.size() + vec2(20.0, 10.0));
            painter.rect_filled(back, 12.0, colours.shade);
            painter.galley(back.center() - galley.size() / 2.0, galley, ink);
        }
        Some((None, _)) => {
            let spot = Rect::from_center_size(mark, Vec2::splat(32.0));
            painter.circle_filled(spot.center(), 16.0, colours.shade);
            ui.put(spot.shrink(6.0), egui::Spinner::new().color(ink));
        }
        _ => {}
    }
    if !drawn {
        let icon = if matches!(item.content, Content::Video { .. }) {
            Icon::Video
        } else {
            Icon::Image
        };
        theme::paint_icon(
            ui,
            icon,
            Rect::from_center_size(space.center(), Vec2::splat(48.0)),
            48.0,
            ink.gamma_multiply(0.6),
        );
    }
    if let Some(caption) = caption {
        let galley = painter.layout(
            caption.to_owned(),
            theme::regular(15.0),
            ink,
            (rect.width() - 48.0).max(0.0),
        );
        let strip = Rect::from_min_max(pos2(rect.left(), rect.bottom() - band), rect.max);
        painter.rect_filled(strip, 0.0, colours.shade);
        painter.galley(strip.center() - galley.size() / 2.0, galley, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Chat, Content};
    use crate::status::LIFETIME;

    const NOW: i64 = 1_000_000;

    #[test]
    fn long_text_shrinks_to_fit_and_short_text_stays_large() {
        let ctx = egui::Context::default();
        let long = "A long update that keeps on going. ".repeat(20);
        let mut sizes = (0.0, 0.0, 0.0);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let size = text_size(ui, &long, 520.0, 300.0);
            let height = ui
                .fonts_mut(|fonts| fonts.layout(long.clone(), theme::regular(size), INK, 520.0))
                .size()
                .y;
            sizes = (text_size(ui, "Hi", 520.0, 300.0), size, height);
        });
        output.textures_delta.clear();
        let (short, long_size, long_height) = sizes;
        assert_eq!(short, 26.0);
        assert!(long_size < 26.0, "{long_size}");
        assert!(long_height <= 300.0, "{long_height}");
    }

    fn item(sender: &str, own: bool, at: i64) -> Item {
        Item {
            id: format!("{sender}-{at}"),
            sender: sender.into(),
            own,
            name: None,
            timestamp: at,
            content: Content::Text {
                text: "Hello".into(),
                preview: None,
            },
            background: None,
            thumbnail: None,
            seen: false,
            viewers: Vec::new(),
        }
    }

    fn ids(app: &App) -> Vec<String> {
        shown(app, NOW)
            .into_iter()
            .map(|item| item.id.clone())
            .collect()
    }

    #[test]
    fn only_our_own_until_the_blocklist_is_known_and_never_blocked_or_locked_authors() {
        let root = tempfile::tempdir().unwrap();
        let mut app = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        let (ada, bob, cy) = (
            "15550001001@s.whatsapp.net",
            "15550001002@s.whatsapp.net",
            "15550001003@s.whatsapp.net",
        );
        app.statuses = vec![
            item("me@s.whatsapp.net", true, NOW),
            item(ada, false, NOW),
            item(bob, false, NOW),
            item(cy, false, NOW),
            item(ada, false, NOW - LIFETIME),
        ];
        let mine = format!("me@s.whatsapp.net-{NOW}");
        assert_eq!(ids(&app), std::slice::from_ref(&mine));
        app.blocklist.ids = Some([bob.to_owned()].into());
        let mut locked = Chat::new(cy.into(), "Cy".into());
        locked.locked = true;
        app.chats.push(locked);
        assert_eq!(ids(&app), [mine, format!("{ada}-{NOW}")]);
    }

    #[test]
    fn stepping_on_stays_among_the_muted_or_among_the_rest() {
        let root = tempfile::tempdir().unwrap();
        let mut app = App::headless(
            crate::paths::AppDirs::under(root.path()),
            crate::settings::Settings::default(),
        )
        .0;
        app.blocklist.ids = Some(Default::default());
        app.statuses = vec![
            item("me", true, NOW),
            item("ada", false, NOW),
            item("bob", false, NOW),
        ];
        app.status_mutes = ["bob".to_owned()].into();
        let senders = |app: &App, from: &str| -> Vec<String> {
            walkable(app, NOW, from)
                .into_iter()
                .map(|item| item.sender.clone())
                .collect()
        };
        assert_eq!(senders(&app, "ada"), ["me", "ada"]);
        assert_eq!(senders(&app, "bob"), ["me", "bob"]);
        let items = walkable(&app, NOW, "ada");
        let place = locate(&items, "ada", &format!("ada-{NOW}"), &[]).unwrap();
        assert_eq!(place.next, None, "never on into a muted contact");
    }

    #[test]
    fn each_author_once_by_their_newest_update_and_ours_apart() {
        let items = [
            item("b", false, 50),
            item("me", true, 40),
            item("a", false, 30),
            item("b", false, 20),
        ];
        let refs: Vec<&Item> = items.iter().collect();
        let grouped: Vec<_> = authors(&refs, &[])
            .into_iter()
            .map(|author| {
                (
                    author.sender,
                    author
                        .updates
                        .iter()
                        .map(|item| item.timestamp)
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(grouped, [("b", vec![50, 20]), ("a", vec![30])]);
    }

    #[test]
    fn the_viewer_walks_each_author_oldest_first_then_the_next_and_ours_alone() {
        let items = [
            item("b", false, 50),
            item("me", true, 45),
            item("a", false, 30),
            item("b", false, 20),
            item("me", true, 10),
        ];
        let refs: Vec<&Item> = items.iter().collect();
        let key = |sender: &str, at: i64| Some((sender.to_owned(), format!("{sender}-{at}")));
        // b's older update first: the second bar of two follows it.
        assert_eq!(
            locate(&refs, "b", "b-20", &[]),
            Some(Place {
                position: 0,
                count: 2,
                previous: None,
                next: key("b", 50),
            })
        );
        assert_eq!(
            locate(&refs, "b", "b-50", &[]),
            Some(Place {
                position: 1,
                count: 2,
                previous: key("b", 20),
                next: key("a", 30),
            })
        );
        assert_eq!(locate(&refs, "a", "a-30", &[]).unwrap().next, None);
        // Our own play on their own, never into a contact's.
        assert_eq!(
            locate(&refs, "me", "me-45", &[]),
            Some(Place {
                position: 1,
                count: 2,
                previous: key("me", 10),
                next: None,
            })
        );
        assert_eq!(locate(&refs, "a", "gone", &[]), None);
        // The order fixed when the viewer opened wins over the newest first.
        let fixed = ["a".to_owned(), "b".to_owned()];
        assert_eq!(
            locate(&refs, "a", "a-30", &fixed).unwrap().next,
            key("b", 20)
        );
        assert_eq!(locate(&refs, "b", "b-50", &fixed).unwrap().next, None);
    }
}
