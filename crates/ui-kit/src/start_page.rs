//! The start page as a component: a rail of entries beside a titled body (action tiles, the
//! recent files and the samples, or a section of the host's tiles or reviews). The host gives
//! every label, icon, thumbnail and what each entry stands for (`A`); [`show`] draws the page and
//! returns the entry chosen this frame, which the host runs. Nothing here knows the app.
//!
//! Tiles and samples take a host [`Icon`] (a kit icon name, a texture or the host's painter);
//! context menus use the shared Item definition. Thumbnails are textures the host made.

use std::borrow::Cow;

use egui::vec2;

pub use crate::Icon;
use crate::{FileView, RecoveryMessage};
use solidcraft_theme::Tokens;

/// Text the host gives: borrowed when it has it, owned when it formatted it this frame.
pub type Label<'a> = Cow<'a, str>;

/// The whole page. `id` names it (`{id}:page`, `{id}:back`, `{id}:recent:N`, `{id}:sample:N`…).
pub struct Page<'a, A> {
    pub id: &'a str,
    /// The narrow layout's menu title, standing for the rail.
    pub name: Label<'a>,
    /// Whether the page takes input (not while a file picker or a load is up).
    pub interactive: bool,
    /// Left out when there is no document to go back to (the page shown at launch).
    pub back: Option<Back<'a, A>>,
    pub rail: Vec<RailItem<'a, A>>,
    pub title: Label<'a>,
    pub hint: Label<'a>,
    /// An error shown under the hint.
    pub error: Option<Label<'a>>,
    pub body: Body<'a, A>,
}

/// The rail's first row, back to the open document.
pub struct Back<'a, A> {
    /// The label, with `{name}` for the document's name.
    pub template: Label<'a>,
    pub document: Label<'a>,
    pub shortcut: Label<'a>,
    pub chosen: A,
    /// Escape chooses the row too, while none of the page's own menus is open. Off for a host
    /// that handles Escape itself, for example to close its own windows over the page first.
    pub escape: bool,
}

pub enum RailItem<'a, A> {
    Entry(RailEntry<'a, A>),
    Separator,
}

pub struct RailEntry<'a, A> {
    pub id: Label<'a>,
    pub label: Label<'a>,
    /// The key hint drawn at the row's end (empty for none).
    pub shortcut: Label<'a>,
    pub selected: bool,
    pub enabled: bool,
    pub chosen: A,
}

pub enum Body<'a, A> {
    /// Boxed: the start section is far larger than the other bodies.
    Start(Box<Start<'a, A>>),
    Tiles(Tiles<'a, A>),
    Reviews(Reviews<'a, A>),
}

/// The start section: an optional recovery banner, the action tiles, the recent files and the
/// samples.
pub struct Start<'a, A> {
    pub banner: Option<Banner<'a, A>>,
    /// Hide the wide navigation rail on a host's actual launch landing screen.
    pub full_width_landing: bool,
    pub hero_title: Label<'a>,
    pub hero_lede: Label<'a>,
    pub open_file_title: Label<'a>,
    pub file_formats: Vec<Label<'a>>,
    pub more_formats_label: Label<'a>,
    pub actions_title: Label<'a>,
    pub actions_hint: Label<'a>,
    pub mechanical_title: Label<'a>,
    pub mechanical_description: Label<'a>,
    pub electronics_title: Label<'a>,
    pub electronics_description: Label<'a>,
    pub simulation_title: Label<'a>,
    pub simulation_description: Label<'a>,
    pub planned_label: Label<'a>,
    pub data_title: Label<'a>,
    pub data_description: Label<'a>,
    pub version_control_title: Label<'a>,
    pub version_control_description: Label<'a>,
    pub more_actions_title: Label<'a>,
    pub actions: Tiles<'a, A>,
    pub recent_title: Label<'a>,
    /// Shown when there are no recent files.
    pub recent_empty: Label<'a>,
    pub recent: Vec<Recent<'a, A>>,
    pub samples_title: Label<'a>,
    pub samples: Vec<Sample<'a, A>>,
    pub feed_release_label: Label<'a>,
    pub feed_contributors_label: Label<'a>,
    pub feed_release_action: Label<'a>,
    pub feed_contributors_action: Label<'a>,
    pub feed_release_detail: Label<'a>,
    pub feed_contributors_detail: Label<'a>,
    pub feed_release_url: Label<'a>,
    pub feed_contributors_url: Label<'a>,
}

/// A grid of action tiles; `grid` keeps its widgets' state apart from other grids.
pub struct Tiles<'a, A> {
    pub grid: &'a str,
    pub tiles: Vec<Tile<'a, A>>,
}

pub struct Tile<'a, A> {
    pub id: Label<'a>,
    pub icon: Icon<'a>,
    pub title: Label<'a>,
    pub hint: Label<'a>,
    /// Drawn as the page's main action.
    pub primary: bool,
    pub chosen: A,
}

pub struct Banner<'a, A> {
    pub title: Label<'a>,
    pub before_filename: Label<'a>,
    pub filename: Label<'a>,
    pub after_filename: Label<'a>,
    pub recover: (Label<'a>, A),
    pub discard: Option<(Label<'a>, A)>,
    /// A close (×) after the buttons, with its hover text: hides the banner, keeps the designs.
    pub close: Option<(Label<'a>, A)>,
}

pub struct Recent<'a, A> {
    pub title: Label<'a>,
    pub path: Label<'a>,
    pub when: Label<'a>,
    pub kind: Label<'a>,
    /// What hovering the row says about the file's signing provenance, when it has any.
    pub security: Option<Label<'a>>,
    pub thumbnail: Option<crate::PreviewArt>,
    /// No picture could be made: a dimmed placeholder rather than a loading one.
    pub thumbnail_failed: bool,
    pub chosen: A,
    /// The row's context menu.
    pub menu: Vec<(crate::Item, A)>,
}

pub struct Sample<'a, A> {
    pub title: Label<'a>,
    pub description: Label<'a>,
    pub icon: Icon<'a>,
    pub thumbnail: Option<crate::PreviewArt>,
    pub chosen: A,
}

/// A list of entries to review (the recoverable designs), each with a keep and a drop action.
pub struct Reviews<'a, A> {
    /// Shown when the list is empty.
    pub empty: Label<'a>,
    pub items: Vec<Review<'a, A>>,
}

pub struct Review<'a, A> {
    pub title: Label<'a>,
    pub detail: Label<'a>,
    pub recover: (Label<'a>, A),
    pub discard: (Label<'a>, A),
}

/// Draw the page; the entry chosen this frame, if any.
pub fn show<A>(ui: &mut egui::Ui, page: Page<'_, A>) -> Option<A> {
    let t = Tokens::get();
    let Page { id, name, interactive, back, rail, title, hint, error, body } = page;
    let mut chosen = None;
    let landing = matches!(&body, Body::Start(start) if start.full_width_landing);
    let escape = interactive
        && back.as_ref().is_some_and(|back| back.escape)
        && !egui::Popup::is_any_open(ui.ctx())
        && !crate::Menu::any_open(ui.ctx())
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    let mut rail = Some((back, rail));
    let mut body = Some(body);
    FileView::page(ui, |ui| {
        ui.add_enabled_ui(interactive, |ui| {
            let full = ui.available_rect_before_wrap();
            solidcraft_ui_registry::publish_rect(&format!("{id}:page"), full);
            let narrow = full.width() < t.file_nav_width + FileView::tile_min_width() + t.file_content_inset_x * 2.0;
            let navigation_id = format!("{id}_navigation");
            if landing {
                if let Some(body) = body.take() {
                    content(ui, id, (title.as_ref(), hint.as_ref(), error.as_deref()), body, narrow, &mut chosen);
                }
            } else if narrow {
                FileView::navigation(ui, |ui| {
                    crate::dropdown_menu(ui, navigation_id.as_str(), &name, |ui| {
                        ui.set_min_width(t.file_nav_width);
                        FileView::navigation(ui, |ui| {
                            if let Some((back, rail)) = rail.take() {
                                navigation(ui, id, back, rail, escape, &mut chosen);
                            }
                            if chosen.is_some() {
                                ui.close();
                            }
                        });
                    });
                });
                if let Some(body) = body.take() {
                    content(ui, id, (title.as_ref(), hint.as_ref(), error.as_deref()), body, true, &mut chosen);
                }
            } else {
                let rail_rect = egui::Rect::from_min_size(full.min, vec2(t.file_nav_width, full.height()));
                FileView::rail(ui, rail_rect, |ui| {
                    egui::ScrollArea::vertical().id_salt(navigation_id.as_str()).auto_shrink([false, false]).show(ui, |ui| {
                        if let Some((back, rail)) = rail.take() {
                            navigation(ui, id, back, rail, escape, &mut chosen);
                        }
                    });
                });
                let body_rect = egui::Rect::from_min_max(egui::pos2(rail_rect.right(), full.top()), full.max);
                ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                    if let Some(body) = body.take() {
                        content(ui, id, (title.as_ref(), hint.as_ref(), error.as_deref()), body, false, &mut chosen);
                    }
                });
            }
        });
    });
    // The narrow layout draws the rail only while its menu is open.
    if escape
        && chosen.is_none()
        && let Some((Some(back), _)) = rail.take()
    {
        chosen = Some(back.chosen);
    }
    chosen
}

fn navigation<A>(ui: &mut egui::Ui, id: &str, back: Option<Back<'_, A>>, rail: Vec<RailItem<'_, A>>, escape: bool, chosen: &mut Option<A>) {
    if let Some(back) = back {
        let back_id = format!("{id}:back");
        let response = FileView::back_to(ui, &back_id, &back.template, &back.document, &back.shortcut);
        publish(&back_id, &response);
        if response.clicked() || escape {
            *chosen = Some(back.chosen);
        }
    }
    for item in rail {
        match item {
            RailItem::Separator => FileView::separator(ui),
            RailItem::Entry(entry) => {
                let response = FileView::nav_row(ui, &entry.id, &entry.label, &entry.shortcut, entry.selected, entry.enabled);
                publish(&entry.id, &response);
                if response.clicked() {
                    *chosen = Some(entry.chosen);
                }
            }
        }
    }
}

fn publish(id: &str, response: &egui::Response) {
    solidcraft_ui_registry::publish_handle(id, response.rect.center());
    solidcraft_ui_registry::publish_rect(id, response.rect);
}

fn content<A>(ui: &mut egui::Ui, id: &str, heading: (&str, &str, Option<&str>), body: Body<'_, A>, narrow: bool, chosen: &mut Option<A>) {
    let t = Tokens::get();
    let (title, hint, error) = heading;
    let has_hero = matches!(&body, Body::Start(start) if !start.hero_title.is_empty());
    let mut body = Some(body);
    FileView::content(ui, narrow, |ui| {
        egui::ScrollArea::vertical().id_salt(format!("{id}_content")).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if !has_hero {
                FileView::title(ui, title);
                ui.add_space(t.space_6);
                FileView::subtitle(ui, hint);
                ui.add_space(t.file_section_gap);
            }
            if let Some(message) = error {
                crate::text(ui, message, crate::Text::Error(&format!("{id}_status")));
            }
            match body.take() {
                Some(Body::Start(start)) => start_content(ui, id, *start, chosen),
                Some(Body::Tiles(tiles)) => tile_grid(ui, tiles, chosen),
                Some(Body::Reviews(reviews)) => review_list(ui, id, reviews, chosen),
                None => {}
            }
        });
    });
}

fn tile_grid<A>(ui: &mut egui::Ui, tiles: Tiles<'_, A>, chosen: &mut Option<A>) {
    let Tiles { grid, tiles } = tiles;
    let mut tiles: Vec<Option<Tile<'_, A>>> = tiles.into_iter().map(Some).collect();
    FileView::grid(ui, grid, FileView::tile_min_width(), tiles.len(), |ui, index, width| {
        let Some(tile) = tiles.get_mut(index).and_then(Option::take) else { return };
        let response = FileView::action_tile(ui, &tile.id, width, tile.icon, &tile.title, &tile.hint, tile.primary);
        publish(&tile.id, &response);
        if response.clicked() {
            *chosen = Some(tile.chosen);
        }
    });
}

fn start_content<A>(ui: &mut egui::Ui, id: &str, start: Start<'_, A>, chosen: &mut Option<A>) {
    let t = Tokens::get();
    let Start {
        banner,
        full_width_landing: _,
        hero_title,
        hero_lede,
        open_file_title,
        file_formats,
        more_formats_label,
        actions_title,
        actions_hint,
        mechanical_title,
        mechanical_description,
        electronics_title,
        electronics_description,
        simulation_title,
        simulation_description,
        planned_label,
        data_title,
        data_description,
        version_control_title,
        version_control_description,
        more_actions_title,
        actions,
        recent_title,
        recent_empty,
        recent,
        samples_title,
        samples,
        feed_release_label,
        feed_contributors_label,
        feed_release_action,
        feed_contributors_action,
        feed_release_detail,
        feed_contributors_detail,
        feed_release_url,
        feed_contributors_url,
    } = start;

    if let Some(banner) = banner {
        let banner_id = format!("{id}:recovery");
        let message = RecoveryMessage {
            title: &banner.title,
            before_filename: &banner.before_filename,
            filename: &banner.filename,
            after_filename: &banner.after_filename,
        };
        let (recover_label, recover_chosen) = banner.recover;
        let (discard_label, discard_chosen) = banner.discard.map_or((None, None), |(label, chosen)| (Some(label), Some(chosen)));
        let (close_label, close_chosen) = banner.close.map_or((None, None), |(label, chosen)| (Some(label), Some(chosen)));
        let (recover, discard, close) = match close_label.as_deref() {
            Some(close) => FileView::recovery_banner_closable(ui, &banner_id, message, &recover_label, discard_label.as_deref(), close),
            None => {
                let (recover, discard) = FileView::recovery_banner(ui, &banner_id, message, &recover_label, discard_label.as_deref());
                (recover, discard, None)
            }
        };
        publish(&format!("{banner_id}:recover"), &recover);
        if recover.clicked() {
            *chosen = Some(recover_chosen);
        }
        if let (Some(discard), Some(discard_chosen)) = (discard, discard_chosen) {
            publish(&format!("{banner_id}:discard"), &discard);
            if discard.clicked() {
                *chosen = Some(discard_chosen);
            }
        }
        if let (Some(close), Some(close_chosen)) = (close, close_chosen) {
            publish(&format!("{banner_id}:close"), &close);
            if close.clicked() {
                *chosen = Some(close_chosen);
            }
        }
        ui.add_space(t.file_section_gap);
    }

    let Tiles { grid, tiles } = actions;
    let mut open_tile = None;
    let mut import_tile = None;
    let mut action_tiles = Vec::with_capacity(tiles.len());
    for tile in tiles {
        match tile.id.as_ref() {
            "home:open_tile" if open_tile.is_none() => open_tile = Some(tile),
            "home:import" if import_tile.is_none() => import_tile = Some(tile),
            _ => action_tiles.push(tile),
        }
    }
    let main = StartMain {
        copy: DisciplineCopy {
            title: actions_title,
            hint: actions_hint,
            mechanical_title,
            mechanical_description,
            electronics_title,
            electronics_description,
            simulation_title,
            simulation_description,
            planned_label,
            data_title,
            data_description,
            version_control_title,
            version_control_description,
            more_actions_title,
        },
        actions: Tiles { grid, tiles: action_tiles },
        recent_title,
        recent_empty,
        recent,
    };
    let side = StartSide {
        open_file_title,
        open_tile,
        import_tile,
        file_formats,
        more_formats_label,
        feed: FeedCopy {
            release_label: feed_release_label,
            contributors_label: feed_contributors_label,
            release_action: feed_release_action,
            contributors_action: feed_contributors_action,
            release_detail: feed_release_detail,
            contributors_detail: feed_contributors_detail,
            release_url: feed_release_url,
            contributors_url: feed_contributors_url,
        },
    };

    let available_width = ui.available_width();
    let side_width = (available_width * 0.28).max(t.form_card_width + t.space_24 * 3.0).min(available_width * 0.4);
    let gap = t.file_grid_gap;
    let wide_breakpoint = side_width + t.form_card_width * 2.0 + gap * 2.0;
    if available_width >= wide_breakpoint {
        let main_width = (available_width - side_width - gap).max(t.form_card_width);
        split_columns(
            ui,
            main_width,
            side_width,
            chosen,
            |ui, chosen| {
                if !hero_title.is_empty() {
                    hero_panel(ui, &hero_title, &hero_lede);
                    ui.add_space(t.file_section_gap);
                }
                main_content(ui, id, main, chosen);
            },
            |ui, chosen| {
                side_content(ui, id, side, chosen);
            },
        );
    } else {
        if !hero_title.is_empty() {
            hero_panel(ui, &hero_title, &hero_lede);
            ui.add_space(t.file_section_gap);
        }
        side_content(ui, id, side, chosen);
        ui.add_space(t.file_section_gap);
        main_content(ui, id, main, chosen);
    }

    ui.add_space(t.file_section_gap);
    FileView::section(ui, &samples_title, t.space_10, |ui| {
        let (shown, picks): (Vec<_>, Vec<_>) =
            samples.into_iter().map(|sample| ((sample.title, sample.description, sample.icon, sample.thumbnail), sample.chosen)).unzip();
        let cards: Vec<_> = shown
            .iter()
            .map(|(title, description, icon, thumbnail)| crate::SampleCard { title, description, icon: *icon, thumbnail: *thumbnail })
            .collect();
        let sample_id = format!("{id}:sample");
        let responses = FileView::sample_grid(ui, &sample_id, &cards);
        for ((index, response), pick) in responses.into_iter().enumerate().zip(picks) {
            publish(&format!("{sample_id}:{index}"), &response);
            if response.clicked() {
                *chosen = Some(pick);
            }
        }
    });
}

fn split_columns<A>(
    ui: &mut egui::Ui,
    main_width: f32,
    side_width: f32,
    chosen: &mut Option<A>,
    main: impl FnOnce(&mut egui::Ui, &mut Option<A>),
    side: impl FnOnce(&mut egui::Ui, &mut Option<A>),
) {
    let t = Tokens::get();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = t.file_grid_gap;
        let main_rect = egui::Rect::from_min_size(ui.next_widget_position(), vec2(main_width, 0.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(main_rect).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
            ui.set_width(main_width);
            main(ui, chosen);
        });
        let side_rect = egui::Rect::from_min_size(ui.next_widget_position(), vec2(side_width, 0.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(side_rect).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
            ui.set_width(side_width);
            side(ui, chosen);
        });
    });
}

fn hero_panel(ui: &mut egui::Ui, title: &str, lede: &str) {
    let t = Tokens::get();
    crate::Container::show_backing(
        ui,
        egui::Frame::NONE
            .fill(t.file_surface)
            .stroke(t.tertiary_border(t.file_border))
            .corner_radius(t.radius_lg)
            .inner_margin(egui::Margin::same(t.space_24 as i8)),
        |ui| {
            let panel = ui.available_rect_before_wrap();
            draw_blueprint_grid(ui.painter(), panel);
            ui.set_min_height(232.0);
            ui.spacing_mut().item_spacing.y = t.space_4;
            let art_width = (ui.available_width() * 0.27).clamp(230.0, 360.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    let text_width = (ui.available_width() - art_width - t.space_12).min(ui.available_width() * 0.66).max(t.form_card_width * 0.7);
                    ui.set_width(text_width);
                    ui.label(egui::RichText::new(title).font(crate::type_face::semibold(t.font_display * 1.22)).color(t.form_ink));
                    FileView::subtitle(ui, lede);
                });
                ui.add_space(t.space_12);
                let art_size = vec2(art_width, 176.0);
                let (rect, _) = ui.allocate_exact_size(art_size, egui::Sense::hover());
                draw_hero_art(ui.painter(), rect);
            });
        },
    );
}

fn draw_blueprint_grid(painter: &egui::Painter, rect: egui::Rect) {
    let stroke = egui::Stroke::new(1.0, Tokens::get().file_border.gamma_multiply(0.20));
    let step = 36.0;
    let mut x = rect.left() + step - rect.left().rem_euclid(step);
    while x < rect.right() {
        painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], stroke);
        x += step;
    }
    let mut y = rect.top() + step - rect.top().rem_euclid(step);
    while y < rect.bottom() {
        painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], stroke);
        y += step;
    }
}

fn draw_hero_art(painter: &egui::Painter, rect: egui::Rect) {
    let t = Tokens::get();
    let point = |x: f32, y: f32| egui::pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y);
    let outline = egui::Stroke::new(2.0, t.mesh_accent);
    let edge = egui::Stroke::new(1.4, t.mesh_accent.gamma_multiply(0.78));
    let pcb = egui::Stroke::new(2.0, t.warning);
    for (from, to) in [
        ((0.08, 0.62), (0.34, 0.25)),
        ((0.34, 0.25), (0.91, 0.25)),
        ((0.91, 0.25), (0.69, 0.62)),
        ((0.69, 0.62), (0.08, 0.62)),
        ((0.08, 0.62), (0.08, 0.84)),
        ((0.08, 0.84), (0.69, 0.84)),
        ((0.69, 0.84), (0.69, 0.62)),
        ((0.91, 0.25), (0.91, 0.52)),
        ((0.69, 0.62), (0.91, 0.52)),
    ] {
        painter.line_segment([point(from.0, from.1), point(to.0, to.1)], outline);
    }
    for (from, to) in [
        ((0.36, 0.45), (0.56, 0.45)),
        ((0.56, 0.45), (0.61, 0.39)),
        ((0.61, 0.39), (0.77, 0.39)),
        ((0.58, 0.52), (0.77, 0.52)),
        ((0.72, 0.38), (0.72, 0.52)),
    ] {
        painter.line_segment([point(from.0, from.1), point(to.0, to.1)], pcb);
    }
    painter.rect_stroke(
        egui::Rect::from_min_max(point(0.63, 0.41), point(0.69, 0.49)),
        t.radius_sm,
        egui::Stroke::new(1.6, t.warning),
        egui::StrokeKind::Inside,
    );
    painter.line_segment([point(0.18, 0.73), point(0.57, 0.73)], edge);
    painter.line_segment([point(0.29, 0.68), point(0.29, 0.78)], edge);
    for at in [point(0.35, 0.45), point(0.82, 0.52)] {
        painter.circle_stroke(at, t.space_4 * 0.85, egui::Stroke::new(1.8, t.accent));
    }
    for at in [point(0.2, 0.69), point(0.55, 0.75)] {
        painter.circle_stroke(at, 3.5, egui::Stroke::new(1.5, t.mesh_accent));
    }
}

struct DisciplineCopy<'a> {
    title: Label<'a>,
    hint: Label<'a>,
    mechanical_title: Label<'a>,
    mechanical_description: Label<'a>,
    electronics_title: Label<'a>,
    electronics_description: Label<'a>,
    simulation_title: Label<'a>,
    simulation_description: Label<'a>,
    planned_label: Label<'a>,
    data_title: Label<'a>,
    data_description: Label<'a>,
    version_control_title: Label<'a>,
    version_control_description: Label<'a>,
    more_actions_title: Label<'a>,
}

struct StartMain<'a, A> {
    copy: DisciplineCopy<'a>,
    actions: Tiles<'a, A>,
    recent_title: Label<'a>,
    recent_empty: Label<'a>,
    recent: Vec<Recent<'a, A>>,
}

struct FeedCopy<'a> {
    release_label: Label<'a>,
    contributors_label: Label<'a>,
    release_action: Label<'a>,
    contributors_action: Label<'a>,
    release_detail: Label<'a>,
    contributors_detail: Label<'a>,
    release_url: Label<'a>,
    contributors_url: Label<'a>,
}

struct StartSide<'a, A> {
    open_file_title: Label<'a>,
    open_tile: Option<Tile<'a, A>>,
    import_tile: Option<Tile<'a, A>>,
    file_formats: Vec<Label<'a>>,
    more_formats_label: Label<'a>,
    feed: FeedCopy<'a>,
}

fn main_content<A>(ui: &mut egui::Ui, id: &str, main: StartMain<'_, A>, chosen: &mut Option<A>) {
    let StartMain { copy, actions, recent_title, recent_empty, recent } = main;
    let DisciplineCopy {
        title: actions_title,
        hint: actions_hint,
        mechanical_title,
        mechanical_description,
        electronics_title,
        electronics_description,
        simulation_title,
        simulation_description,
        planned_label,
        data_title,
        data_description,
        version_control_title,
        version_control_description,
        more_actions_title,
    } = copy;
    let t = Tokens::get();
    let mut mechanical = Vec::new();
    let mut more = Vec::new();
    for tile in actions.tiles {
        match tile.id.as_ref() {
            "home:new_mm" | "home:new_part" | "home:new_assembly" => mechanical.push(tile),
            _ => more.push(tile),
        }
    }

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = t.space_12;
        ui.label(egui::RichText::new(actions_title.as_ref()).font(crate::type_face::semibold(t.font_intro * 1.12)).color(t.form_ink));
        ui.add_space(t.space_2);
        ui.label(egui::RichText::new(actions_hint.as_ref()).font(egui::FontId::proportional(t.font_label * 1.08)).color(t.file_dim));
    });
    ui.add_space(t.space_10);

    let disciplines = [
        (&mechanical_title, &mechanical_description, WorkspaceArt::Mechanical, false),
        (&electronics_title, &electronics_description, WorkspaceArt::Electronics, true),
        (&simulation_title, &simulation_description, WorkspaceArt::Simulation, true),
    ];
    let mut mechanical = Some(mechanical);
    FileView::grid(ui, "home_disciplines", t.form_card_width, disciplines.len(), |ui, index, width| {
        let Some((title, description, art, planned)) = disciplines.get(index) else { return };
        let mut actions = Vec::new();
        if index == 0 {
            if let Some(available) = mechanical.take() {
                actions = available;
            }
        }
        discipline_card(ui, &format!("{id}:discipline:{index}"), width, title, description, *art, *planned, &planned_label, actions, chosen);
    });

    ui.add_space(t.space_12);
    let planned_cards =
        [(&data_title, &data_description, WorkspaceArt::Data), (&version_control_title, &version_control_description, WorkspaceArt::VersionControl)];
    FileView::grid(ui, "home_planned", t.form_card_width, planned_cards.len(), |ui, index, width| {
        let Some((title, description, art)) = planned_cards.get(index) else { return };
        planned_card(ui, width, title, description, *art, &planned_label);
    });

    if !more.is_empty() {
        ui.add_space(t.file_section_gap);
        FileView::section(ui, &more_actions_title, t.space_10, |ui| {
            tile_grid(ui, Tiles { grid: "home_more", tiles: more }, chosen);
        });
    }

    ui.add_space(t.file_section_gap);
    FileView::section(ui, &recent_title, t.space_10, |ui| {
        if recent.is_empty() {
            FileView::detail(ui, &recent_empty);
            return;
        }
        FileView::recent_list(ui, |ui| {
            for (index, row) in recent.into_iter().enumerate() {
                let row_id = format!("{id}:recent:{index}");
                let response = FileView::recent_row(
                    ui,
                    &row_id,
                    crate::RecentRow {
                        title: &row.title,
                        path: &row.path,
                        when: &row.when,
                        workspace: &row.kind,
                        thumbnail: row.thumbnail,
                        thumbnail_failed: row.thumbnail_failed,
                        security: row.security.as_deref(),
                    },
                );
                publish(&row_id, &response);
                if crate::Menu::context_active(&response) {
                    let mut menu = row.menu.into_iter().map(Some).collect::<Vec<_>>();
                    let entries = menu.iter().filter_map(|entry| entry.as_ref().map(|(item, _)| item.clone())).collect::<Vec<_>>();
                    if let Some(picked) = crate::Menu::context_items(&response, &entries)
                        && let Some(index) = menu.iter().position(|entry| entry.as_ref().is_some_and(|(item, _)| item.id == picked.id))
                        && let Some((_, action)) = menu.get_mut(index).and_then(Option::take)
                    {
                        *chosen = Some(action);
                    }
                }
                if response.clicked() {
                    *chosen = Some(row.chosen);
                }
            }
        });
    });
}

#[derive(Clone, Copy)]
enum WorkspaceArt {
    Mechanical,
    Electronics,
    Simulation,
    Data,
    VersionControl,
}

fn workspace_accent(art: WorkspaceArt) -> egui::Color32 {
    let t = Tokens::get();
    match art {
        WorkspaceArt::Mechanical => t.mesh_accent,
        WorkspaceArt::Electronics => t.warning,
        WorkspaceArt::Simulation => t.render_accent,
        WorkspaceArt::Data | WorkspaceArt::VersionControl => t.file_dim,
    }
}

fn discipline_card<A>(
    ui: &mut egui::Ui,
    id: &str,
    width: f32,
    title: &str,
    description: &str,
    art: WorkspaceArt,
    planned: bool,
    planned_label: &str,
    actions: Vec<Tile<'_, A>>,
    chosen: &mut Option<A>,
) {
    let t = Tokens::get();
    let count = actions.len();
    let mut actions: Vec<_> = actions.into_iter().map(Some).collect();
    let response = crate::Container::show_backing(
        ui,
        egui::Frame::NONE.fill(t.file_surface).stroke(t.tertiary_border(t.file_border)).corner_radius(t.radius_lg).inner_margin(t.space_16),
        |ui| {
            ui.set_width(width - 32.0);
            let accent = workspace_accent(art);
            let art_height = 132.0;
            let (art_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), art_height), egui::Sense::hover());
            ui.painter().rect_filled(art_rect, t.radius_md, accent.gamma_multiply(0.09));
            draw_workspace_art(ui.painter(), art_rect, art);
            ui.add_space(t.space_8);
            ui.label(egui::RichText::new(title).font(crate::type_face::semibold(t.font_button * 1.14)).color(t.form_ink));
            ui.add_space(t.space_4);
            FileView::detail(ui, description);
            ui.add_space(t.space_10);
            if planned {
                planned_badge(ui, planned_label);
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space_8;
                    for index in 0..count {
                        let Some(tile) = actions.get_mut(index).and_then(Option::take) else { continue };
                        let button_width = (ui.available_width() - t.space_8).min(150.0).max(108.0);
                        let fill = if tile.primary { accent } else { t.file_background };
                        let ink = if tile.primary { egui::Color32::WHITE } else { t.form_ink };
                        let response = ui
                            .add_sized(
                                vec2(button_width, 40.0),
                                egui::Button::new(egui::RichText::new(tile.title.as_ref()).color(ink))
                                    .fill(fill)
                                    .stroke(t.tertiary_border(if tile.primary { accent } else { t.file_border })),
                            )
                            .on_hover_text(tile.hint.as_ref());
                        publish(&tile.id, &response);
                        if response.clicked() {
                            *chosen = Some(tile.chosen);
                        }
                    }
                });
            }
        },
    );
    publish(&format!("{id}:card"), &response.response);
}

fn planned_card(ui: &mut egui::Ui, width: f32, title: &str, description: &str, art: WorkspaceArt, planned_label: &str) {
    let t = Tokens::get();
    crate::Container::show_backing(
        ui,
        egui::Frame::NONE.fill(t.file_surface).stroke(t.tertiary_border(t.file_border)).corner_radius(t.radius_lg).inner_margin(t.space_16),
        |ui| {
            ui.set_width(width - 32.0);
            ui.horizontal_top(|ui| {
                let icon = egui::Rect::from_min_size(ui.next_widget_position(), vec2(42.0, 42.0));
                let _ = ui.allocate_exact_size(icon.size(), egui::Sense::hover());
                draw_workspace_art(ui.painter(), icon, art);
                ui.add_space(t.space_8);
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - t.space_8).max(0.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(title).font(crate::type_face::semibold(t.font_button)).color(t.form_ink));
                        planned_badge(ui, planned_label);
                    });
                    ui.add_space(t.space_2);
                    FileView::detail(ui, description);
                });
            });
        },
    );
}

fn planned_badge(ui: &mut egui::Ui, label: &str) {
    let t = Tokens::get();
    egui::Frame::NONE
        .fill(t.file_background)
        .stroke(t.tertiary_border(t.file_border))
        .corner_radius(t.radius_md)
        .inner_margin(egui::Margin::symmetric(t.space_8 as i8, t.space_2 as i8))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).font(egui::FontId::proportional(t.font_small)).color(t.file_dim));
        });
}

fn draw_workspace_art(painter: &egui::Painter, rect: egui::Rect, art: WorkspaceArt) {
    let t = Tokens::get();
    let point = |x: f32, y: f32| egui::pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y);
    let (accent, secondary) = match art {
        WorkspaceArt::Mechanical => (t.mesh_accent, t.file_primary_border),
        WorkspaceArt::Electronics => (t.surface_accent, t.warning),
        WorkspaceArt::Simulation => (t.render_accent, t.file_primary_border),
        WorkspaceArt::Data => (t.file_dim, t.file_border),
        WorkspaceArt::VersionControl => (t.file_dim, t.file_primary_border),
    };
    let stroke = egui::Stroke::new(2.0, accent);
    let detail = egui::Stroke::new(1.2, secondary);
    match art {
        WorkspaceArt::Mechanical => {
            for (a, b) in [
                ((0.18, 0.62), (0.42, 0.34)),
                ((0.42, 0.34), (0.78, 0.34)),
                ((0.78, 0.34), (0.60, 0.57)),
                ((0.60, 0.57), (0.18, 0.62)),
                ((0.18, 0.62), (0.18, 0.82)),
                ((0.18, 0.82), (0.60, 0.82)),
                ((0.60, 0.82), (0.60, 0.57)),
                ((0.78, 0.34), (0.78, 0.55)),
                ((0.60, 0.57), (0.78, 0.55)),
            ] {
                painter.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
            }
            painter.circle_stroke(point(0.72, 0.68), (rect.width() * 0.025).clamp(2.0, 5.0), detail);
        }
        WorkspaceArt::Electronics => {
            let board = egui::Rect::from_min_max(point(0.18, 0.18), point(0.82, 0.82));
            painter.rect_stroke(board, t.radius_md, egui::Stroke::new(1.5, accent), egui::StrokeKind::Inside);
            let center = egui::Rect::from_center_size(board.center(), vec2(board.width() * 0.22, board.height() * 0.28));
            painter.rect_stroke(center, t.radius_sm, detail, egui::StrokeKind::Inside);
            let tracks = [
                (point(0.18, 0.34), point(0.38, 0.34)),
                (point(0.62, 0.34), point(0.82, 0.34)),
                (point(0.18, 0.67), point(0.38, 0.67)),
                (point(0.62, 0.67), point(0.82, 0.67)),
                (point(0.30, 0.18), point(0.30, 0.34)),
                (point(0.70, 0.67), point(0.70, 0.82)),
            ];
            for (from, to) in tracks {
                painter.line_segment([from, to], detail);
            }
            for at in [point(0.18, 0.34), point(0.82, 0.34), point(0.18, 0.67), point(0.82, 0.67)] {
                painter.circle_filled(at, 3.0, accent);
            }
        }
        WorkspaceArt::Simulation => {
            painter.line_segment([point(0.18, 0.82), point(0.18, 0.18)], stroke);
            painter.line_segment([point(0.18, 0.82), point(0.84, 0.82)], stroke);
            let curve = [point(0.25, 0.72), point(0.36, 0.67), point(0.48, 0.42), point(0.58, 0.28), point(0.68, 0.52), point(0.82, 0.4)];
            for segment in curve.windows(2) {
                if let [from, to] = segment {
                    painter.line_segment([*from, *to], detail);
                }
            }
            painter.circle_filled(point(0.58, 0.28), 4.5, accent);
        }
        WorkspaceArt::Data => {
            let left = rect.left() + rect.width() * 0.15;
            let right = rect.right() - rect.width() * 0.15;
            let top = rect.top() + rect.height() * 0.16;
            let bottom = rect.bottom() - rect.height() * 0.16;
            painter.rect_stroke(
                egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom)),
                t.radius_sm,
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [0.4, 0.6, 0.8] {
                let at = rect.left() + rect.width() * x;
                painter.line_segment([egui::pos2(at, top), egui::pos2(at, bottom)], detail);
            }
            for y in [0.4, 0.62] {
                let at = rect.top() + rect.height() * y;
                painter.line_segment([egui::pos2(left, at), egui::pos2(right, at)], detail);
            }
        }
        WorkspaceArt::VersionControl => {
            let a = point(0.28, 0.2);
            let b = point(0.72, 0.46);
            let c = point(0.28, 0.8);
            painter.line_segment([a, b], stroke);
            painter.line_segment([b, c], stroke);
            painter.line_segment([point(0.28, 0.46), b], stroke);
            for at in [a, b, c, point(0.28, 0.46)] {
                painter.circle_filled(at, (rect.width() * 0.08).clamp(2.0, 5.0), accent);
            }
        }
    }
}

fn side_content<A>(ui: &mut egui::Ui, id: &str, side: StartSide<'_, A>, chosen: &mut Option<A>) {
    let StartSide { open_file_title, open_tile, import_tile, file_formats, more_formats_label, feed } = side;
    if let Some(tile) = open_tile {
        open_file_panel(ui, &open_file_title, tile, import_tile, file_formats, &more_formats_label, chosen);
        ui.add_space(Tokens::get().file_section_gap);
    }
    feed_panel(ui, id, feed);
}

fn open_file_panel<A>(
    ui: &mut egui::Ui,
    title: &str,
    tile: Tile<'_, A>,
    import: Option<Tile<'_, A>>,
    formats: Vec<Label<'_>>,
    more_formats: &str,
    chosen: &mut Option<A>,
) {
    let t = Tokens::get();
    crate::Container::show_backing(
        ui,
        egui::Frame::NONE.fill(t.file_surface).stroke(t.tertiary_border(t.file_border)).corner_radius(t.radius_lg).inner_margin(t.space_16),
        |ui| {
            ui.set_min_height(230.0);
            FileView::section_title(ui, title);
            ui.add_space(t.space_12);
            let button_id = tile.id.as_ref();
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 106.0), egui::Sense::click());
            ui.painter().rect_filled(rect, t.radius_md, t.file_background);
            draw_dashed_outline(ui.painter(), rect.shrink(1.0), egui::Stroke::new(1.5, t.file_border));
            ui.painter().text(
                egui::pos2(rect.center().x, rect.center().y - 6.0),
                egui::Align2::CENTER_BOTTOM,
                tile.title.as_ref(),
                crate::type_face::semibold(t.font_button),
                t.form_ink,
            );
            ui.painter().text(
                egui::pos2(rect.center().x, rect.center().y + 5.0),
                egui::Align2::CENTER_TOP,
                tile.hint.as_ref(),
                egui::FontId::proportional(t.font_label),
                t.file_dim,
            );
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tile.title.as_ref()));
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tile.hint.as_ref());
            publish(button_id, &response);
            if response.clicked() {
                *chosen = Some(tile.chosen);
            }
            if !formats.is_empty() {
                ui.add_space(t.space_10);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space_4;
                    for format in formats {
                        format_chip(ui, &format);
                    }
                    if !more_formats.is_empty() {
                        format_chip(ui, more_formats);
                    }
                });
            }
            if let Some(import) = import {
                ui.add_space(t.space_8);
                let response = ui
                    .add_sized(
                        vec2(ui.available_width(), t.file_action_height),
                        egui::Button::new(import.title.as_ref()).fill(t.file_background).stroke(t.tertiary_border(t.file_border)),
                    )
                    .on_hover_text(import.hint.as_ref());
                publish(&import.id, &response);
                if response.clicked() {
                    *chosen = Some(import.chosen);
                }
            }
        },
    );
}

fn draw_dashed_outline(painter: &egui::Painter, rect: egui::Rect, stroke: egui::Stroke) {
    let dash = |from: egui::Pos2, to: egui::Pos2| {
        let delta = to - from;
        let length = delta.length();
        if length <= 0.0 {
            return;
        }
        let direction = delta / length;
        let mut at = 0.0;
        while at < length {
            let end = (at + 6.0).min(length);
            painter.line_segment([from + direction * at, from + direction * end], stroke);
            at += 10.0;
        }
    };
    dash(rect.left_top(), rect.right_top());
    dash(rect.right_top(), rect.right_bottom());
    dash(rect.right_bottom(), rect.left_bottom());
    dash(rect.left_bottom(), rect.left_top());
}

fn format_chip(ui: &mut egui::Ui, label: &str) {
    let t = Tokens::get();
    egui::Frame::NONE
        .fill(t.file_background)
        .stroke(t.tertiary_border(t.file_border))
        .corner_radius(t.radius_sm)
        .inner_margin(egui::Margin::symmetric(t.space_8 as i8, t.space_2 as i8))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).font(egui::FontId::proportional(t.font_small)).color(t.file_dim));
        });
}

fn feed_panel(ui: &mut egui::Ui, id: &str, feed: FeedCopy<'_>) {
    let FeedCopy {
        release_label,
        contributors_label,
        release_action,
        contributors_action,
        release_detail,
        contributors_detail,
        release_url,
        contributors_url,
    } = feed;
    let t = Tokens::get();
    crate::Container::show_backing(
        ui,
        egui::Frame::NONE.fill(t.file_surface).stroke(t.tertiary_border(t.file_border)).corner_radius(t.radius_lg).inner_margin(t.space_16),
        |ui| {
            let tab_id = ui.make_persistent_id((id, "release_feed_contributors"));
            let mut contributors_selected = ui.ctx().data(|data| data.get_temp::<bool>(tab_id)).unwrap_or(false);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space_4;
                let latest = ui.selectable_label(!contributors_selected, release_label);
                publish(&format!("{id}:feed:latest"), &latest);
                if latest.clicked() {
                    contributors_selected = false;
                }
                let contributors = ui.selectable_label(contributors_selected, contributors_label);
                publish(&format!("{id}:feed:contributors"), &contributors);
                if contributors.clicked() {
                    contributors_selected = true;
                }
            });
            ui.ctx().data_mut(|data| data.insert_temp(tab_id, contributors_selected));
            ui.add_space(t.space_12);
            let (detail, action, url, action_id) = if contributors_selected {
                (contributors_detail, contributors_action, contributors_url, format!("{id}:feed:open_contributors"))
            } else {
                (release_detail, release_action, release_url, format!("{id}:feed:open_release"))
            };
            FileView::detail(ui, &detail);
            ui.add_space(t.space_10);
            let response = ui.add_sized(
                vec2(ui.available_width(), t.file_action_height),
                egui::Button::new(action).fill(t.file_primary).stroke(t.tertiary_border(t.file_primary_border)),
            );
            publish(&action_id, &response);
            if response.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        },
    );
}

fn review_list<A>(ui: &mut egui::Ui, id: &str, reviews: Reviews<'_, A>, chosen: &mut Option<A>) {
    if reviews.items.is_empty() {
        crate::text(ui, &reviews.empty, crate::Text::Inline);
    }
    for (index, review) in reviews.items.into_iter().enumerate() {
        let review_id = format!("{id}:recovery:{index}");
        let (recover_label, recover_chosen) = review.recover;
        let (discard_label, discard_chosen) = review.discard;
        let (recover, discard) = FileView::recovery_review(ui, &review_id, &review.title, &review.detail, &recover_label, &discard_label);
        publish(&format!("{review_id}:recover"), &recover);
        if recover.clicked() {
            *chosen = Some(recover_chosen);
        }
        if let Some(discard) = discard {
            publish(&format!("{review_id}:discard"), &discard);
            if discard.clicked() {
                *chosen = Some(discard_chosen);
            }
        }
        ui.add_space(Tokens::get().space_12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Picked {
        Back,
        Rail(&'static str),
        Tile(&'static str),
        Recent(usize),
        Forget(usize),
        ShowInFolder(usize),
        Sample(usize),
    }

    /// The texture the second tile's icon is drawn from.
    const HOST_ICON: egui::TextureId = egui::TextureId::User(7);

    /// A start page of plain data: no app, no design, no engine.
    fn page(recent: usize, back: bool) -> Page<'static, Picked> {
        let tile = |id: &'static str, icon, primary| Tile {
            id: id.into(),
            icon,
            title: id.into(),
            hint: "a hint".into(),
            primary,
            chosen: Picked::Tile(id),
        };
        let entry = |id: &'static str, selected, enabled| RailEntry {
            id: id.into(),
            label: id.into(),
            shortcut: "".into(),
            selected,
            enabled,
            chosen: Picked::Rail(id),
        };
        Page {
            id: "start",
            name: "Start page".into(),
            interactive: true,
            back: back.then(|| Back {
                template: "Back to {name}".into(),
                document: "Plate".into(),
                shortcut: "Esc".into(),
                chosen: Picked::Back,
                escape: true,
            }),
            rail: vec![
                RailItem::Entry(entry("start:home", true, true)),
                RailItem::Entry(entry("start:save", false, false)),
                RailItem::Separator,
                RailItem::Entry(entry("start:about", false, true)),
            ],
            title: "Start".into(),
            hint: "Pick something".into(),
            error: None,
            body: Body::Start(Box::new(Start {
                banner: None,
                full_width_landing: false,
                hero_title: "".into(),
                hero_lede: "".into(),
                open_file_title: "Open a file".into(),
                file_formats: vec![".step".into(), ".stp".into(), ".iges".into(), ".stl".into(), ".kicad_pcb".into(), ".dxf".into()],
                more_formats_label: "and many more".into(),
                actions_title: "Choose a starting point".into(),
                actions_hint: "Electronics and simulation are planned.".into(),
                mechanical_title: "Mechanical".into(),
                mechanical_description: "Parts, assemblies and drawings.".into(),
                electronics_title: "Electronics".into(),
                electronics_description: "Schematics and PCB design are planned.".into(),
                simulation_title: "Simulation".into(),
                simulation_description: "Engineering studies are planned.".into(),
                planned_label: "Planned".into(),
                data_title: "Data".into(),
                data_description: "Tables and engineering data in your document.".into(),
                version_control_title: "Version control".into(),
                version_control_description: "Branch, compare and merge documents.".into(),
                more_actions_title: "More ways to start".into(),
                actions: Tiles {
                    grid: "start_new",
                    tiles: vec![tile("start:first", Icon::Kit("new"), true), tile("start:second", Icon::Texture(HOST_ICON), false)],
                },
                recent_title: "Recent".into(),
                recent_empty: "Nothing yet".into(),
                recent: (0..recent)
                    .map(|i| Recent {
                        title: format!("part {i}").into(),
                        path: "~/part".into(),
                        when: "Just now".into(),
                        kind: "Surface".into(),
                        security: None,
                        thumbnail: None,
                        thumbnail_failed: false,
                        chosen: Picked::Recent(i),
                        menu: vec![
                            (crate::Item::action("forget", "Remove from list", "delete"), Picked::Forget(i)),
                            (crate::Item::action("folder", "Show in folder", "folder"), Picked::ShowInFolder(i)),
                        ],
                    })
                    .collect(),
                samples_title: "Samples".into(),
                samples: (0..3)
                    .map(|i| Sample {
                        title: format!("sample {i}").into(),
                        description: "a sample".into(),
                        icon: Icon::Kit("box"),
                        thumbnail: None,
                        chosen: Picked::Sample(i),
                    })
                    .collect(),
                feed_release_label: "Latest stable release".into(),
                feed_contributors_label: "Contributors".into(),
                feed_release_action: "View releases".into(),
                feed_contributors_action: "Browse pull requests".into(),
                feed_release_detail: "Release notes and downloads are on GitHub.".into(),
                feed_contributors_detail: "See current contributors and review activity.".into(),
                feed_release_url: "https://github.com/Tanit-Engineering/TANIT/releases".into(),
                feed_contributors_url: "https://github.com/Tanit-Engineering/TANIT/pulls".into(),
            })),
        }
    }

    /// The page drawn frame by frame, with what it chose so far.
    struct Drive {
        ctx: egui::Context,
        screen: egui::Rect,
        recent: usize,
        back: bool,
        chosen: Vec<Picked>,
    }

    impl Drive {
        fn new(size: egui::Vec2, recent: usize) -> Drive {
            let mut drive = Drive {
                ctx: crate::test_support::context(),
                screen: egui::Rect::from_min_size(egui::Pos2::ZERO, size),
                recent,
                back: true,
                chosen: Vec::new(),
            };
            drive.frame(Vec::new());
            drive
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
            solidcraft_ui_registry::clear_handles();
            let input = egui::RawInput { screen_rect: Some(self.screen), focused: true, events, ..Default::default() };
            let (recent, back) = (self.recent, self.back);
            let chosen = &mut self.chosen;
            crate::test_support::raw_frame(&self.ctx, input, |ui| chosen.extend(show(ui, page(recent, back))))
        }

        fn at(name: &str) -> egui::Pos2 {
            solidcraft_ui_registry::handle_at(name).unwrap_or_else(|| panic!("{name} was not drawn"))
        }

        /// Press and release at what `name` published last frame.
        fn click_with(&mut self, name: &str, button: egui::PointerButton) {
            let pos = Self::at(name);
            for pressed in [true, false] {
                self.frame(vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button, pressed, modifiers: Default::default() }]);
            }
        }

        fn click(&mut self, name: &str) {
            self.click_with(name, egui::PointerButton::Primary);
        }

        fn escape(&mut self) {
            let key =
                |pressed| egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
            self.frame(vec![key(true), key(false)]);
        }
    }

    fn click(size: egui::Vec2, name: &str, recent: usize) -> Vec<Picked> {
        let mut drive = Drive::new(size, recent);
        drive.click(name);
        drive.chosen
    }

    #[test]
    fn start_page_from_plain_data_returns_the_tile_clicked() {
        let wide = egui::vec2(1400.0, 900.0);
        assert_eq!(click(wide, "start:second", 0), [Picked::Tile("start:second")]);
        assert_eq!(click(wide, "start:first", 0), [Picked::Tile("start:first")]);
    }

    #[test]
    fn start_page_returns_the_rail_entry_recent_and_sample_clicked() {
        let wide = egui::vec2(1400.0, 900.0);
        assert_eq!(click(wide, "start:back", 2), [Picked::Back]);
        assert_eq!(click(wide, "start:about", 2), [Picked::Rail("start:about")]);
        assert_eq!(click(wide, "start:recent:1", 2), [Picked::Recent(1)]);
        assert_eq!(click(wide, "start:sample:2", 2), [Picked::Sample(2)]);
    }

    #[test]
    fn start_page_disabled_rail_entry_returns_nothing() {
        assert_eq!(click(egui::vec2(1400.0, 900.0), "start:save", 0), []);
    }

    #[test]
    fn start_page_recent_context_menu_returns_the_entry_picked() {
        for (entry, picked) in [("menu:Remove from list", Picked::Forget(1)), ("menu:Show in folder", Picked::ShowInFolder(1))] {
            let mut drive = Drive::new(egui::vec2(1400.0, 900.0), 2);
            drive.click_with("start:recent:1", egui::PointerButton::Secondary);
            drive.frame(Vec::new());
            drive.click(entry);
            assert_eq!(drive.chosen, [picked], "{entry}");
        }
    }

    #[test]
    fn start_page_tile_draws_the_hosts_texture_icon() {
        let mut drive = Drive::new(egui::vec2(1400.0, 900.0), 0);
        let output = drive.frame(Vec::new());
        let tile = solidcraft_ui_registry::rect_of("start:second").unwrap();
        let mut drawn = false;
        for clipped in &output.shapes {
            crate::test_support::each_shape(&clipped.shape, &mut |shape| {
                if let egui::Shape::Mesh(mesh) = shape {
                    drawn |= mesh.texture_id == HOST_ICON && tile.contains_rect(mesh.calc_bounds());
                }
            });
        }
        assert!(drawn, "the second tile draws its icon from the host's texture");
    }

    #[test]
    fn start_page_lays_out_inside_a_narrow_window_and_keeps_its_tiles() {
        assert_eq!(click(egui::vec2(420.0, 800.0), "start:first", 0), [Picked::Tile("start:first")]);
        let page = solidcraft_ui_registry::rect_of("start:page").unwrap();
        assert!(page.contains_rect(solidcraft_ui_registry::rect_of("start:second").unwrap()));
        assert!(solidcraft_ui_registry::handle_at("start:back").is_none(), "the rail folds into the page's menu");
    }

    #[test]
    fn start_page_without_back_draws_no_back_row() {
        let mut drive = Drive::new(egui::vec2(1400.0, 900.0), 0);
        drive.back = false;
        drive.frame(Vec::new());
        assert!(solidcraft_ui_registry::handle_at("start:back").is_none(), "no Back row without a document");
        assert!(solidcraft_ui_registry::handle_at("start:home").is_some(), "the rest of the rail is still drawn");
        drive.escape();
        assert_eq!(drive.chosen, [], "Escape chooses nothing without a Back row");
    }

    #[test]
    fn start_page_escape_chooses_back_only_when_no_page_menu_is_open() {
        for size in [egui::vec2(1400.0, 900.0), egui::vec2(420.0, 800.0)] {
            let mut drive = Drive::new(size, 0);
            drive.escape();
            assert_eq!(drive.chosen, [Picked::Back], "{size:?}");
        }
        let mut drive = Drive::new(egui::vec2(1400.0, 900.0), 2);
        drive.click_with("start:recent:1", egui::PointerButton::Secondary);
        drive.frame(Vec::new());
        assert!(crate::Menu::any_open(&drive.ctx), "the recent row's menu is open");
        drive.escape();
        assert_eq!(drive.chosen, [], "Escape closes the menu, not the page");
    }

    #[test]
    fn start_page_escape_is_left_to_a_host_that_handles_it_itself() {
        let ctx = crate::test_support::context();
        let key = |pressed| egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        let mut chosen = Vec::new();
        for events in [Vec::new(), vec![key(true), key(false)]] {
            solidcraft_ui_registry::clear_handles();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0));
            let input = egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() };
            crate::test_support::raw_frame(&ctx, input, |ui| {
                let mut page = page(0, true);
                if let Some(back) = page.back.as_mut() {
                    back.escape = false;
                }
                chosen.extend(show(ui, page));
            });
        }
        assert!(solidcraft_ui_registry::handle_at("start:back").is_some(), "the Back row is still drawn");
        assert_eq!(chosen, [], "Escape is the host's when Back's escape is off");
    }
}
