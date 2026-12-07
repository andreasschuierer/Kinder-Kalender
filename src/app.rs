#![allow(deprecated)]
//! Die Oberfläche.

use crate::export;
use crate::holidays::{self, Bundesland, Category, Period};
use crate::model::{self, AptKind, Appointment, Child, ChildBdayMode, DayInfo, HolidayMode, P, Plan, Repeat, Stats};
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin, Pos2, Rect, RichText,
    Sense, Shadow, Stroke, StrokeKind, Ui, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const BG: Color32 = Color32::from_rgb(244, 245, 250);
const CARD: Color32 = Color32::WHITE;
const INK: Color32 = Color32::from_rgb(28, 30, 46);
const MUTED: Color32 = Color32::from_rgb(118, 122, 144);
const LINE: Color32 = Color32::from_rgb(230, 232, 241);
const ACCENT: Color32 = Color32::from_rgb(98, 88, 230);
const GOLD: Color32 = Color32::from_rgb(255, 184, 36);
/// Dezenter gelber Rahmen für Schulferien.
const FERIEN: Color32 = Color32::from_rgb(245, 194, 60);
const GREEN: Color32 = Color32::from_rgb(34, 177, 116);
const RED: Color32 = Color32::from_rgb(230, 72, 72);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Pattern,
    Ferien,
    Termine,
    Familie,
    Export,
    Share,
}

impl Page {
    const ALL: [Page; 7] = [Page::Overview, Page::Pattern, Page::Ferien, Page::Termine, Page::Familie, Page::Export, Page::Share];
    fn label(self) -> &'static str {
        match self {
            Page::Overview => "Jahresübersicht",
            Page::Pattern => "Wechselmodell",
            Page::Ferien => "Ferien",
            Page::Termine => "Feste Termine",
            Page::Familie => "Geburtstage & Familie",
            Page::Export => "PDF & Kalender",
            Page::Share => "Gemeinsam planen",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Page::Overview => "📅",
            Page::Pattern => "🔁",
            Page::Ferien => "☀",
            Page::Termine => "📌",
            Page::Familie => "🎂",
            Page::Export => "📤",
            Page::Share => "👥",
        }
    }
    fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "Wer hat die Kinder wann? Klicke Tage an – oder ziehe über mehrere – um sie zuzuweisen.",
            Page::Pattern => "Der Alltags-Rhythmus – als Vorlage, Prozentwert oder Tag für Tag.",
            Page::Ferien => "Eigene Regeln für jede Ferienart, passend zum Bundesland.",
            Page::Termine => "Dienstreisen, Schichten, Urlaub – der Plan richtet sich danach.",
            Page::Familie => "Namen, Farben und wie Geburtstage aufgeteilt werden.",
            Page::Export => "Überblick als PDF und Termine für den Apple-Kalender.",
            Page::Share => "Ein Plan für beide: teilen, gemeinsam ändern und zusammen bestätigen.",
        }
    }
}

/// Was nach einem Datei-Dialog passieren soll.
enum DialogJob {
    SavePdf(Vec<u8>),
    SaveIcs(String),
    ShareCreate,
    ShareOpen,
    SendPlan,
    ImportPlan,
}

struct NewApt {
    parent: P,
    title: String,
    start: NaiveDate,
    end: NaiveDate,
    kind: AptKind,
    repeat: Repeat,
    until: NaiveDate,
}

pub struct KinderApp {
    plan: Plan,
    year: i32,
    page: Page,
    /// Ausgewählte Tage (Mehrfachauswahl).
    selected: std::collections::BTreeSet<NaiveDate>,
    sel_anchor: Option<NaiveDate>,
    drag_start: Option<NaiveDate>,
    drag_base: std::collections::BTreeSet<NaiveDate>,
    hovered: Option<NaiveDate>,
    target_pct: f32,
    new_apt: NewApt,
    ical_only: Option<P>,
    status: Option<(String, bool)>,
    last_file: Option<PathBuf>,
    last_saved: String,
    last_save_check: f64,
    screenshot: Option<PathBuf>,
    frame: u32,
    shot_done: Arc<AtomicBool>,
    local: model::Local,
    last_plan: Plan,
    file_mtime: Option<std::time::SystemTime>,
    share_status: Option<(String, bool)>,
    /// Offener Datei-Dialog (läuft in einem eigenen Thread, damit macOS das Fenster nicht mitten im Zeichnen unterbricht).
    dialog: Option<(DialogJob, std::sync::mpsc::Receiver<Option<PathBuf>>)>,
    /// Uhrzeit, die für mehrere ausgewählte Übergabetage gesetzt werden soll.
    multi_time: Option<(u32, u32)>,
}

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn tint(c: Color32, t: f32) -> Color32 {
    let m = |a: u8| (a as f32 + (255.0 - a as f32) * t) as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

fn wd_name(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Montag",
        Weekday::Tue => "Dienstag",
        Weekday::Wed => "Mittwoch",
        Weekday::Thu => "Donnerstag",
        Weekday::Fri => "Freitag",
        Weekday::Sat => "Samstag",
        Weekday::Sun => "Sonntag",
    }
}

fn long_date(d: NaiveDate) -> String {
    format!("{}, {}. {} {}", wd_name(d.weekday()), d.day(), export::month_name(d.month0() as usize), d.year())
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut bold_list = fallback.clone();
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Avenir Next.ttc") {
        let mut reg = egui::FontData::from_owned(bytes.clone());
        reg.index = 7;
        let mut b = egui::FontData::from_owned(bytes);
        b.index = 2;
        fonts.font_data.insert("avenir".into(), Arc::new(reg));
        fonts.font_data.insert("avenir_bold".into(), Arc::new(b));
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "avenir".into());
        bold_list.insert(0, "avenir_bold".into());
    }
    fonts.families.insert(FontFamily::Name("bold".into()), bold_list);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.global_style()).clone();
    use egui::TextStyle;
    style.text_styles = [
        (TextStyle::Heading, FontId::new(24.0, FontFamily::Name("bold".into()))),
        (TextStyle::Body, FontId::proportional(14.5)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size.y = 30.0;
    let v = &mut style.visuals;
    *v = egui::Visuals::light();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::from_rgb(247, 248, 252);
    v.override_text_color = Some(INK);
    v.selection.bg_fill = tint(ACCENT, 0.75);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    let r = CornerRadius::same(10);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.inactive.bg_fill = Color32::from_rgb(240, 241, 248);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(240, 241, 248);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.hovered.bg_fill = Color32::from_rgb(230, 229, 252);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(230, 229, 252);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, tint(ACCENT, 0.5));
    v.widgets.active.bg_fill = tint(ACCENT, 0.6);
    v.widgets.active.weak_bg_fill = tint(ACCENT, 0.6);
    v.window_corner_radius = CornerRadius::same(14);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(28) };
    ctx.set_global_style(style);
}

fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
        .stroke(Stroke::new(1.0, Color32::from_rgb(234, 236, 244)))
        .shadow(Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(10) })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn card_title(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).font(bold(17.0)).color(INK));
}

fn hint(ui: &mut Ui, t: &str) {
    if ui.layout().is_horizontal() {
        ui.label(RichText::new(t).size(12.5).color(MUTED));
    } else {
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ui.label(RichText::new(t).size(12.5).color(MUTED));
        });
    }
}

/// Datumsfeld im Format TT.MM.JJJJ.
fn date_edit(ui: &mut Ui, id: Id, d: &mut NaiveDate) -> bool {
    let mut buf: String = ui
        .data_mut(|m| m.get_temp::<String>(id))
        .unwrap_or_else(|| d.format("%d.%m.%Y").to_string());
    let valid = NaiveDate::parse_from_str(buf.trim(), "%d.%m.%Y").is_ok();
    let r = ui.add(
        egui::TextEdit::singleline(&mut buf)
            .id(id)
            .desired_width(96.0)
            .text_color(if valid { INK } else { RED }),
    );
    let mut changed = false;
    if r.changed() {
        if let Ok(nd) = NaiveDate::parse_from_str(buf.trim(), "%d.%m.%Y") {
            if nd != *d {
                *d = nd;
                changed = true;
            }
        }
    }
    if r.has_focus() {
        ui.data_mut(|m| m.insert_temp(id, buf));
    } else {
        ui.data_mut(|m| m.remove::<String>(id));
    }
    changed
}

/// Zwei farbige Auswahl-Pillen für die Elternteile.
fn parent_pick(ui: &mut Ui, names: &[String; 2], colors: &[Color32; 2], v: &mut P) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for p in [P::A, P::B] {
            if pill(ui, &names[p.idx()], colors[p.idx()], *v == p).clicked() && *v != p {
                *v = p;
                changed = true;
            }
        }
    });
    changed
}

fn pill(ui: &mut Ui, text: &str, color: Color32, on: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        if on { bold(13.5) } else { FontId::proportional(13.5) },
        if on { Color32::WHITE } else { INK },
    );
    let size = Vec2::new(galley.size().x + 34.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if on {
        color
    } else if resp.hovered() {
        tint(color, 0.8)
    } else {
        Color32::from_rgb(242, 243, 249)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(15), fill);
    let dot = Pos2::new(rect.left() + 14.0, rect.center().y);
    ui.painter().circle_filled(dot, 4.5, if on { Color32::WHITE } else { color });
    ui.painter().galley(Pos2::new(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0), galley, INK);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE).font(bold(14.0)))
            .fill(ACCENT)
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(0.0, 36.0)),
    )
}

/// Balken mit Anteil A (links) und B (rechts).
fn split_bar(ui: &mut Ui, v: [u32; 2], colors: &[Color32; 2], h: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let p = ui.painter();
    let tot = (v[0] + v[1]) as f32;
    let r = CornerRadius::same((h / 2.0) as u8);
    if tot == 0.0 {
        p.rect_filled(rect, r, LINE);
        return;
    }
    p.rect_filled(rect, r, colors[1]);
    let wa = rect.width() * v[0] as f32 / tot;
    if wa > 0.0 {
        let ra = Rect::from_min_size(rect.min, Vec2::new(wa.max(h), h));
        p.rect_filled(ra, r, colors[0]);
    }
}

impl KinderApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        let mut local = if screenshot.is_some() { model::Local { me: Some(P::A), shared_path: None } } else { model::load_local() };
        let mut plan = if screenshot.is_some() { Plan::default() } else { model::load() };
        let mut share_status = None;
        if let Some(sp) = local.shared_path.clone() {
            match model::load_from(&sp) {
                Ok(p) => plan = p,
                Err(_) if !sp.exists() => {
                    share_status = Some(("Die gemeinsame Datei wurde nicht gefunden – es wird wieder der Plan auf diesem Computer benutzt.".to_string(), false));
                    local.shared_path = None;
                    model::save_local(&local);
                }
                Err(e) => share_status = Some((format!("Gemeinsame Datei konnte nicht gelesen werden: {e}"), false)),
            }
        }
        let file_mtime = local.shared_path.as_deref().and_then(model::modified);
        let last_plan = plan.clone();
        let year = model::default_year();
        let last_saved = serde_json::to_string(&plan).unwrap_or_default();
        let target_pct = plan.pattern_share_b() * 100.0;
        KinderApp {
            plan,
            year,
            page: match std::env::var("KK_PAGE").ok().as_deref() {
                Some("muster") => Page::Pattern,
                Some("ferien") => Page::Ferien,
                Some("termine") => Page::Termine,
                Some("familie") => Page::Familie,
                Some("export") => Page::Export,
                Some("teilen") => Page::Share,
                _ => Page::Overview,
            },
            // nur zum Testen: einen Tag vorauswählen (KK_SELECT=2027-01-01)
            selected: std::env::var("KK_SELECT")
                .ok()
                .map(|v| v.split(',').filter_map(|x| NaiveDate::parse_from_str(x.trim(), "%Y-%m-%d").ok()).collect())
                .unwrap_or_default(),
            sel_anchor: None,
            drag_start: None,
            drag_base: Default::default(),
            hovered: None,
            target_pct,
            new_apt: NewApt {
                parent: P::A,
                title: String::new(),
                start: model::d(year, 1, 1),
                end: model::d(year, 1, 1),
                kind: AptKind::Busy,
                repeat: Repeat::Once,
                until: model::d(year, 12, 31),
            },
            ical_only: None,
            status: None,
            last_file: None,
            last_saved,
            last_save_check: 0.0,
            screenshot,
            frame: 0,
            shot_done: Arc::new(AtomicBool::new(false)),
            local,
            last_plan,
            file_mtime,
            share_status,
            dialog: None,
            multi_time: None,
        }
    }

    fn names(&self) -> [String; 2] {
        [self.plan.parents[0].name.clone(), self.plan.parents[1].name.clone()]
    }
    fn colors(&self) -> [Color32; 2] {
        [c32(self.plan.parents[0].color), c32(self.plan.parents[1].color)]
    }

    fn current_path(&self) -> PathBuf {
        self.local.shared_path.clone().unwrap_or_else(model::data_file)
    }

    /// Speichert eigene Änderungen (mit Verlaufseintrag) und übernimmt Änderungen aus der gemeinsamen Datei.
    fn autosave(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some() {
            return;
        }
        let now = ctx.input(|i| i.time);
        if now - self.last_save_check < 1.0 {
            return;
        }
        self.last_save_check = now;
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
        let current = serde_json::to_string(&self.plan).unwrap_or_default();
        let unsaved = current != self.last_saved;

        // Änderungen der anderen Seite übernehmen
        if let Some(sp) = self.local.shared_path.clone() {
            let m = model::modified(&sp);
            if m.is_some() && m != self.file_mtime && !unsaved {
                if let Ok(other) = model::load_from(&sp) {
                    let s = serde_json::to_string(&other).unwrap_or_default();
                    if s != self.last_saved {
                        let who = other.log.last().and_then(|l| l.who).map(|w| other.name(w).to_string());
                        let when = chrono::Local::now().format("%H:%M");
                        self.share_status = Some((
                            match who {
                                Some(w) => format!("{when} Uhr: Neue Änderungen von {w} übernommen."),
                                None => format!("{when} Uhr: Neue Änderungen übernommen."),
                            },
                            true,
                        ));
                        self.plan = other;
                        self.last_plan = self.plan.clone();
                        self.last_saved = s;
                    }
                    self.file_mtime = m;
                }
                return;
            }
        }

        // Eigene Änderungen speichern
        if unsaved {
            let me = self.local.me;
            let old = self.last_plan.clone();
            for t in self.plan.changed_sections(&old) {
                self.plan.add_log(me, t);
            }
            let path = self.current_path();
            match model::save_to(&self.plan, &path) {
                Ok(()) => {
                    self.last_saved = serde_json::to_string(&self.plan).unwrap_or_default();
                    self.last_plan = self.plan.clone();
                    self.file_mtime = model::modified(&path);
                }
                Err(e) => {
                    self.share_status = Some((format!("Speichern fehlgeschlagen: {e}"), false));
                }
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else { return };
        self.frame += 1;
        ctx.request_repaint();
        if self.frame == 120 {
            let done = self.shot_done.clone();
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size();
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in img.pixels() {
                    buf.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
                }
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Some(im) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    if let Err(e) = im.save(&path) {
                        eprintln!("Screenshot konnte nicht gespeichert werden: {e}");
                    }
                }
                done.store(true, Ordering::SeqCst);
                ctx2.request_repaint();
            });
        }
        if self.shot_done.load(Ordering::SeqCst) || self.frame > 600 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    // ------------------------------------------------------------ Seitenleiste

    fn sidebar(&mut self, ui: &mut Ui, st: &Stats) {
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
            let p = ui.painter();
            let [ca, cb] = self.colors();
            p.rect_filled(r, CornerRadius::same(11), ca);
            let half = Rect::from_min_max(Pos2::new(r.center().x, r.top()), r.max);
            p.rect_filled(half, CornerRadius { nw: 0, sw: 0, ne: 11, se: 11 }, cb);
            p.circle_filled(r.center() + Vec2::new(-6.0, 2.0), 5.0, Color32::WHITE);
            p.circle_filled(r.center() + Vec2::new(7.0, 3.0), 3.8, Color32::WHITE);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("Kinder Kalender").font(bold(17.0)));
                ui.label(RichText::new("Betreuung gemeinsam planen").size(11.5).color(MUTED));
            });
        });
        ui.add_space(26.0);
        for pg in Page::ALL {
            let on = self.page == pg;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
            let p = ui.painter();
            if on {
                p.rect_filled(rect, CornerRadius::same(12), tint(ACCENT, 0.86));
            } else if resp.hovered() {
                p.rect_filled(rect, CornerRadius::same(12), Color32::from_rgb(238, 239, 247));
            }
            let col = if on { ACCENT } else { MUTED };
            p.text(Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, pg.icon(), FontId::proportional(16.0), col);
            p.text(
                Pos2::new(rect.left() + 44.0, rect.center().y),
                Align2::LEFT_CENTER,
                pg.label(),
                if on { bold(14.5) } else { FontId::proportional(14.5) },
                if on { INK } else { Color32::from_rgb(70, 74, 96) },
            );
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.page = pg;
            }
            ui.add_space(2.0);
        }

        {
            let free = ui.available_height() - 140.0;
            if free > 0.0 {
                ui.add_space(free);
            }
            Frame::new().fill(Color32::from_rgb(247, 247, 253)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(14)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.label(RichText::new(format!("Aufteilung {}", self.year)).font(bold(13.0)));
                    split_bar(ui, st.total, &self.colors(), 10.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} {:.0} %", self.plan.name(P::A), Stats::pct(st.total, P::A))).size(12.0).color(MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} {:.0} %", self.plan.name(P::B), Stats::pct(st.total, P::B))).size(12.0).color(MUTED));
                        });
                    });
                });
            });
            ui.add_space(6.0);
            if self.plan.both_approved() {
                ui.label(RichText::new("✔ Von beiden bestätigt").size(12.5).color(GREEN));
            } else if self.local.shared_path.is_some() {
                ui.label(RichText::new("👥 Gemeinsamer Plan").size(12.5).color(ACCENT));
            }
            hint(ui, if self.screenshot.is_some() { "Beispieldaten" } else { "✔ Wird automatisch gespeichert" });
        }
    }

    // ------------------------------------------------------------ Kopfzeile

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(self.page.label()).font(bold(26.0)));
                ui.label(RichText::new(self.page.subtitle()).size(13.5).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Bundesland
                egui::ComboBox::from_id_salt("bl_head")
                    .width(200.0)
                    .selected_text(self.plan.bundesland.name())
                    .show_ui(ui, |ui| {
                        for bl in Bundesland::ALL {
                            ui.selectable_value(&mut self.plan.bundesland, bl, bl.name());
                        }
                    });
                ui.add_space(4.0);
                // Jahr
                Frame::new().fill(CARD).corner_radius(CornerRadius::same(10)).stroke(Stroke::new(1.0, LINE)).inner_margin(Margin::symmetric(4, 2)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if ui.add(egui::Button::new(RichText::new("›").font(bold(22.0)).color(ACCENT)).frame(false)).clicked() {
                            self.year += 1;
                        }
                        ui.label(RichText::new(self.year.to_string()).font(bold(16.0)));
                        if ui.add(egui::Button::new(RichText::new("‹").font(bold(22.0)).color(ACCENT)).frame(false)).clicked() {
                            self.year -= 1;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.checkbox(&mut self.plan.include_next_january, format!("+ Januar {}", self.year + 1))
                    .on_hover_text("Januar des Folgejahres zur Vorausplanung anzeigen – auch im PDF und Kalender-Export");
            });
        });
    }

    // ------------------------------------------------------------ Jahresübersicht

    fn overview(&mut self, ui: &mut Ui, days: &[DayInfo], st: &Stats) {
        egui::Panel::right("ov_side")
            .exact_size(330.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin { left: 16, right: 0, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                // feste Breite: nichts in der Seitenleiste darf den Kalender verschieben
                let w = ui.available_width();
                egui::ScrollArea::vertical().id_salt("ov_side_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_min_width(w);
                    ui.set_max_width(w);
                    self.split_card(ui, st);
                    ui.add_space(12.0);
                    self.day_card(ui, days);
                });
            });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let vis_h = ui.available_height();
            let src = egui::containers::scroll_area::ScrollSource { scroll_bar: true, mouse_wheel: true, ..egui::containers::scroll_area::ScrollSource::NONE };
            egui::ScrollArea::vertical().id_salt("grid_scroll").scroll_source(src).auto_shrink([false, false]).show(ui, |ui| {
                self.year_grid(ui, days, vis_h);
            });
        });
    }

    fn split_card(&mut self, ui: &mut Ui, st: &Stats) {
        let colors = self.colors();
        card(ui, |ui| {
            card_title(ui, &format!("Aufteilung {}", self.year));
            ui.add_space(4.0);
            // Ring
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 150.0), Sense::hover());
            let c = rect.center();
            let r = 58.0;
            let p = ui.painter();
            let tot = (st.total[0] + st.total[1]).max(1) as f32;
            let fa = st.total[0] as f32 / tot;
            let arc = |from: f32, to: f32, col: Color32| {
                let n = ((to - from) * 120.0).max(2.0) as usize;
                let pts: Vec<Pos2> = (0..=n)
                    .map(|i| {
                        let t = from + (to - from) * i as f32 / n as f32;
                        let a = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
                        c + Vec2::new(a.cos(), a.sin()) * r
                    })
                    .collect();
                p.add(egui::Shape::line(pts, Stroke::new(18.0, col)));
            };
            arc(0.0, fa, colors[0]);
            arc(fa, 1.0, colors[1]);
            p.text(c + Vec2::new(0.0, -8.0), Align2::CENTER_CENTER, format!("{:.0} : {:.0}", fa * 100.0, 100.0 - fa * 100.0), bold(22.0), INK);
            p.text(c + Vec2::new(0.0, 16.0), Align2::CENTER_CENTER, "Prozent", FontId::proportional(12.0), MUTED);
            ui.add_space(4.0);
            for pp in [P::A, P::B] {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 6.0, colors[pp.idx()]);
                    ui.label(RichText::new(format!("Kids bei {}", self.plan.name(pp))).font(bold(14.0)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{:.1} %", Stats::pct(st.total, pp))).font(bold(14.0)));
                        ui.label(RichText::new(format!("{} Tage", st.total[pp.idx()])).color(MUTED).size(13.0));
                    });
                });
            }
            ui.add_space(8.0);
            for (label, v) in [("Schulzeit", st.school), ("Ferien", st.holiday), ("Wochenenden", st.weekend)] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(12.5).color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{:.0} % / {:.0} %", Stats::pct(v, P::A), Stats::pct(v, P::B))).size(12.5));
                    });
                });
                split_bar(ui, v, &colors, 7.0);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("🔄 {} Übergaben", st.handovers)).size(13.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if st.conflicts > 0 {
                        ui.label(RichText::new(format!("⚠ {} Konflikte", st.conflicts)).size(13.0).color(RED));
                    } else {
                        ui.label(RichText::new("✔ Keine Konflikte").size(13.0).color(GREEN));
                    }
                });
            });
            if st.visits[0] + st.visits[1] > 0 {
                let names = self.names();
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "☀ Tagsüber ohne Übernachtung: {} {} · {} {} (nicht in den Prozenten)",
                            names[0], st.visits[0], names[1], st.visits[1]
                        ))
                        .size(12.5)
                        .color(MUTED),
                    )
                    .wrap(),
                );
            }
        });
    }

    fn day_card(&mut self, ui: &mut Ui, days: &[DayInfo]) {
        let colors = self.colors();
        if self.selected.len() > 1 {
            self.multi_card(ui, days);
            self.overrides_card(ui);
            return;
        }
        let single = self.selected.iter().next().copied();
        let show = single.or(self.hovered);
        card(ui, |ui| {
            let Some(date) = show else {
                card_title(ui, "Tag ansehen");
                hint(ui, "Fahre über einen Tag, um zu sehen, warum die Kinder dort sind. Ein Klick wählt den Tag aus – dann kannst du ihn ändern.");
                ui.add_space(4.0);
                selection_help(ui);
                ui.add_space(6.0);
                legend(ui, &colors, &self.names(), &self.plan.handover());
                return;
            };
            let Some(di) = days.iter().find(|d| d.date == date).cloned() else {
                card_title(ui, &long_date(date));
                hint(ui, "Dieser Tag liegt nicht im angezeigten Jahr.");
                return;
            };
            card_title(ui, &long_date(date));
            ui.add_space(2.0);
            Frame::new().fill(colors[di.who.idx()]).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("Kids bei {}", self.plan.name(di.who))).font(bold(16.0)).color(Color32::WHITE));
                ui.label(RichText::new(self.plan.reason_text(&di.reason)).size(12.5).color(Color32::from_white_alpha(230)));
            });
            if let Some(prev) = di.handover_from {
                ui.add_space(4.0);
                Frame::new().fill(tint(colors[prev.idx()], 0.85)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(24.0, 20.0), Sense::hover());
                        paint_day(ui.painter(), r, 5.0, Some(colors[prev.idx()]), colors[di.who.idx()]);
                        // umbrechen statt verbreitern – sonst wächst die Seitenleiste und der Kalender springt
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Übergabetag: bis {h} Uhr bei {}, ab {h} Uhr bei {}",
                                    self.plan.name(prev),
                                    self.plan.name(di.who),
                                    h = self.plan.handover_at(date)
                                ))
                                .size(13.0),
                            )
                            .wrap(),
                        );
                    });
                    // eigene Uhrzeit für genau diesen Tag
                    let (mut h, mut m) = self.plan.handover_hm(date);
                    let custom = self.plan.handover_times.contains_key(&date);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Übergabe um").size(13.0));
                        let a = time_edit(ui, &mut h, &mut m);
                        ui.label(RichText::new("Uhr").size(13.0));
                        if a {
                            if (h, m) == (self.plan.handover_h, self.plan.handover_m) {
                                self.plan.handover_times.remove(&date);
                            } else {
                                self.plan.handover_times.insert(date, (h, m));
                            }
                        }
                        if custom {
                            if ui.small_button(format!("↺ Standard {}", self.plan.handover())).clicked() {
                                self.plan.handover_times.remove(&date);
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for (qh, qm, l) in [(8, 0, "08:00 Schule"), (12, 0, "12:00"), (15, 0, "15:00"), (19, 0, "19:00")] {
                            if (qh, qm) != (self.plan.handover_h, self.plan.handover_m) && ui.small_button(l).clicked() {
                                self.plan.handover_times.insert(date, (qh, qm));
                            }
                        }
                    });
                    if custom {
                        ui.label(RichText::new("Eigene Uhrzeit für diesen Tag").size(12.0).color(MUTED));
                    }
                });
            }
            ui.add_space(4.0);
            if let Some(c) = di.ferien {
                ui.label(RichText::new(format!("☀ {}", c.name())).size(13.0));
            }
            if let Some(f) = di.feiertag {
                ui.label(RichText::new(format!("● Feiertag: {f}")).size(13.0).color(GREEN));
            }
            for b in &di.birthdays {
                ui.label(RichText::new(format!("🎂 {b}")).size(13.0));
            }
            for (p, t, k) in &di.appointments {
                let what = if *k == AptKind::Busy { "verhindert" } else { "mit Kindern" };
                ui.label(RichText::new(format!("📌 {t} – {} ({what})", self.plan.name(*p))).size(13.0));
            }
            if let Some(v) = di.visit {
                ui.label(RichText::new(format!("☀ Tagsüber bei {} ({}), ohne Übernachtung", self.plan.name(v.who), v.time_text())).size(13.0));
            }
            if let Some(c) = &di.conflict {
                ui.label(RichText::new(format!("⚠ {c}")).size(13.0).color(RED));
            }
            if single == Some(date) {
                ui.add_space(6.0);
                ui.label(RichText::new("Diesen Tag festlegen").font(bold(13.0)).color(MUTED));
                let names = self.names();
                let mut cur = self.plan.overrides.get(&date).copied().unwrap_or(di.who);
                if parent_pick(ui, &names, &colors, &mut cur) {
                    self.plan.overrides.insert(date, cur);
                }
                // Ganzer Tag beim anderen Elternteil, ohne Übernachtung
                ui.add_space(6.0);
                ui.label(RichText::new("Ganzer Tag ohne Übernachtung").font(bold(13.0)).color(MUTED));
                let night = di.who;
                match self.plan.day_visits.get(&date).copied().filter(|v| v.who != night) {
                    Some(mut v) => {
                        let mut remove = false;
                        Frame::new().fill(tint(colors[v.who.idx()], 0.85)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("☀ Tagsüber bei {}, die Nacht bleibt bei {}", names[v.who.idx()], names[night.idx()])).size(13.0),
                                )
                                .wrap(),
                            );
                            let mut changed = false;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("von").size(13.0));
                                changed |= time_edit(ui, &mut v.from.0, &mut v.from.1);
                                ui.label(RichText::new("bis").size(13.0));
                                changed |= time_edit(ui, &mut v.to.0, &mut v.to.1);
                                ui.label(RichText::new("Uhr").size(13.0));
                            });
                            if changed {
                                self.plan.day_visits.insert(date, v);
                            }
                            if ui.small_button("✖ Tagesbesuch entfernen").clicked() {
                                remove = true;
                            }
                        });
                        if remove {
                            self.plan.day_visits.remove(&date);
                        }
                    }
                    None => {
                        let other = night.other();
                        if pill(ui, &format!("☀ Tagsüber bei {}", names[other.idx()]), colors[other.idx()], false)
                            .on_hover_text("Die Kinder verbringen den Tag beim anderen Elternteil und schlafen wie geplant – zählt nicht als Übernachtung.")
                            .clicked()
                        {
                            self.plan.day_visits.insert(date, model::DayVisit { who: other, from: (9, 0), to: (18, 0) });
                        }
                    }
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if self.plan.overrides.contains_key(&date) {
                        if ui.button("↺ Zurück zum Plan").clicked() {
                            self.plan.overrides.remove(&date);
                        }
                    }
                    if ui.button("Auswahl aufheben").clicked() {
                        self.selected.clear();
                    }
                });
                hint(ui, "Tipp: ⌘/Strg-Klick oder Ziehen wählt weitere Tage dazu.");
            }
        });
        self.overrides_card(ui);
    }

    fn multi_card(&mut self, ui: &mut Ui, days: &[DayInfo]) {
        let colors = self.colors();
        let names = self.names();
        let sel: Vec<NaiveDate> = self.selected.iter().copied().collect();
        let (first, last) = (sel[0], sel[sel.len() - 1]);
        let contiguous = (last - first).num_days() as usize + 1 == sel.len();
        let mut cnt = [0u32; 2];
        let mut pinned = 0;
        for d in &sel {
            if let Some(di) = days.iter().find(|x| x.date == *d) {
                cnt[di.who.idx()] += 1;
            }
            if self.plan.overrides.contains_key(d) {
                pinned += 1;
            }
        }
        card(ui, |ui| {
            card_title(ui, &format!("{} Tage ausgewählt", sel.len()));
            hint(
                ui,
                &if contiguous {
                    format!("{} bis {}", long_date(first), long_date(last))
                } else {
                    format!("zwischen {} und {}", first.format("%d.%m.%Y"), last.format("%d.%m.%Y"))
                },
            );
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Bisher: {} {} Tage · {} {} Tage", names[0], cnt[0], names[1], cnt[1])).size(13.0));
            split_bar(ui, cnt, &colors, 7.0);
            ui.add_space(8.0);
            // Übergabezeit für alle Übergabetage in der Auswahl
            let ho_days: Vec<NaiveDate> = days.iter().filter(|d| self.selected.contains(&d.date) && d.handover_from.is_some()).map(|d| d.date).collect();
            if !ho_days.is_empty() {
                ui.label(RichText::new(format!("Übergabezeit für {} Übergabetag{} in der Auswahl", ho_days.len(), if ho_days.len() == 1 { "" } else { "e" })).font(bold(13.0)).color(MUTED));
                let (mut h, mut m) = self.multi_time.unwrap_or((self.plan.handover_h, self.plan.handover_m));
                ui.horizontal_wrapped(|ui| {
                    if time_edit(ui, &mut h, &mut m) {
                        self.multi_time = Some((h, m));
                    }
                    ui.label(RichText::new("Uhr").size(13.0));
                    if ui.button("Übernehmen").clicked() {
                        for d in &ho_days {
                            if (h, m) == (self.plan.handover_h, self.plan.handover_m) {
                                self.plan.handover_times.remove(d);
                            } else {
                                self.plan.handover_times.insert(*d, (h, m));
                            }
                        }
                    }
                    if ho_days.iter().any(|d| self.plan.handover_times.contains_key(d)) && ui.small_button("↺ Standard").clicked() {
                        for d in &ho_days {
                            self.plan.handover_times.remove(d);
                        }
                    }
                });
                ui.add_space(6.0);
            }
            ui.label(RichText::new("Alle ausgewählten Tage zuweisen").font(bold(13.0)).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for p in [P::A, P::B] {
                    let all = cnt[p.idx()] as usize == sel.len();
                    if pill(ui, &format!("Kids bei {}", names[p.idx()]), colors[p.idx()], all).clicked() {
                        for d in &sel {
                            self.plan.overrides.insert(*d, p);
                        }
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                if pinned > 0 && ui.button(format!("↺ Zurück zum Plan ({pinned})")).clicked() {
                    for d in &sel {
                        self.plan.overrides.remove(d);
                    }
                }
                if ui.button("Auswahl aufheben").clicked() {
                    self.selected.clear();
                }
            });
            ui.add_space(4.0);
            selection_help(ui);
        });
    }

    fn overrides_card(&mut self, ui: &mut Ui) {
        let colors = self.colors();
        if !self.plan.overrides.is_empty() {
            ui.add_space(12.0);
            card(ui, |ui| {
                card_title(ui, "Von Hand geänderte Tage");
                let list: Vec<(NaiveDate, P)> = self.plan.overrides.iter().map(|(d, p)| (*d, *p)).collect();
                for (d, p) in list.iter().take(8) {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 5.0, colors[p.idx()]);
                        ui.label(RichText::new(format!("{} → {}", d.format("%d.%m.%Y"), self.plan.name(*p))).size(13.0));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✖").clicked() {
                                self.plan.overrides.remove(d);
                            }
                        });
                    });
                }
                if list.len() > 8 {
                    hint(ui, &format!("… und {} weitere", list.len() - 8));
                }
                if ui.button("Alle Änderungen zurücksetzen").clicked() {
                    self.plan.overrides.clear();
                }
            });
        }
    }

    fn year_grid(&mut self, ui: &mut Ui, days: &[DayInfo], vis_h: f32) {
        let colors = self.colors();
        let avail = ui.available_rect_before_wrap();
        // 12 Monate des Jahres, auf Wunsch plus Januar des Folgejahres (in einer vierten Reihe, scrollbar)
        let mut months: Vec<(i32, usize)> = (0..12).map(|m| (self.year, m)).collect();
        if self.plan.include_next_january {
            months.push((self.year + 1, 0));
        }
        let cols = 4usize;
        let rows = months.len().div_ceil(cols);
        let gap = 14.0;
        let mw = (avail.width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let mh = ((vis_h - gap * 2.0) / 3.0).max(200.0);
        let total = Rect::from_min_size(avail.min, Vec2::new(avail.width(), mh * rows as f32 + gap * (rows as f32 - 1.0)));
        let resp = ui.allocate_rect(total, Sense::click_and_drag());
        let pointer = resp.hover_pos().or_else(|| if resp.dragged() { ui.input(|i| i.pointer.interact_pos()) } else { None });
        let mut cells: Vec<(Rect, NaiveDate)> = Vec::with_capacity(366);
        let painter = ui.painter_at(total.expand(4.0));
        let today = chrono::Local::now().date_naive();
        let mut hovered = None;
        if months.len() > 12 {
            // Hinweis neben dem Januar des Folgejahres
            let y = avail.top() + 3.0 * (mh + gap);
            let x = avail.left() + mw + gap;
            painter.text(Pos2::new(x + 8.0, y + 22.0), Align2::LEFT_CENTER, format!("Vorausplanung: Januar {}", self.year + 1), bold(14.0), MUTED);
            painter.text(
                Pos2::new(x + 8.0, y + 44.0),
                Align2::LEFT_CENTER,
                "Zählt nicht zu den Prozenten dieses Jahres – im PDF und Kalender-Export ist er dabei.",
                FontId::proportional(12.5),
                MUTED,
            );
        }
        for (slot, &(my, m)) in months.iter().enumerate() {
            let x = avail.left() + (slot % cols) as f32 * (mw + gap);
            let y = avail.top() + (slot / cols) as f32 * (mh + gap);
            let mr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(mw, mh));
            painter.add(egui::Shape::Rect(egui::epaint::RectShape::filled(mr.translate(Vec2::new(0.0, 3.0)), 16, Color32::from_black_alpha(6))));
            painter.rect_filled(mr, CornerRadius::same(16), CARD);
            painter.rect_stroke(mr, CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgb(234, 236, 244)), StrokeKind::Inside);
            let title = if my == self.year { export::month_name(m).to_string() } else { format!("{} {}", export::month_name(m), my) };
            let title_r = painter.text(Pos2::new(x + 16.0, y + 22.0), Align2::LEFT_CENTER, title, bold(15.5), INK);
            let in_month = |d: &&DayInfo| d.date.year() == my && d.date.month0() as usize == m;
            let mut cnt = [0u32; 2];
            for di in days.iter().filter(in_month) {
                cnt[di.who.idx()] += 1;
            }
            // Mini-Anteil
            let bw = 54.0;
            let br = Rect::from_min_size(Pos2::new(mr.right() - 16.0 - bw, y + 18.0), Vec2::new(bw, 7.0));
            painter.rect_filled(br, CornerRadius::same(4), colors[1]);
            let tot = (cnt[0] + cnt[1]).max(1) as f32;
            painter.rect_filled(Rect::from_min_size(br.min, Vec2::new(bw * cnt[0] as f32 / tot, 7.0)), CornerRadius::same(4), colors[0]);
            let cnt_txt = format!("{}:{}", cnt[0], cnt[1]);
            let cnt_w = ui.fonts_mut(|f| f.layout_no_wrap(cnt_txt.clone(), FontId::proportional(11.5), MUTED).size().x);
            if br.left() - 6.0 - cnt_w > title_r.right() + 6.0 {
                painter.text(Pos2::new(br.left() - 6.0, y + 22.0), Align2::RIGHT_CENTER, cnt_txt, FontId::proportional(11.5), MUTED);
            }

            let gx = x + 10.0;
            let gw = mw - 20.0;
            let cw = gw / 7.0;
            let top = y + 40.0;
            for (i, wd) in ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"].iter().enumerate() {
                painter.text(Pos2::new(gx + cw * (i as f32 + 0.5), top + 6.0), Align2::CENTER_CENTER, *wd, FontId::proportional(11.0), MUTED);
            }
            let ch = ((mh - 58.0) / 6.0).min(cw);
            let first = model::d(my, m as u32 + 1, 1);
            let off = first.weekday().num_days_from_monday() as usize;
            for di in days.iter().filter(in_month) {
                let k = off + di.date.day0() as usize;
                let cell = Rect::from_min_size(Pos2::new(gx + cw * (k % 7) as f32, top + 14.0 + ch * (k / 7) as f32), Vec2::new(cw, ch)).shrink(1.5);
                let base = colors[di.who.idx()];
                // Jeder Tag in der vollen Farbe des Elternteils; Schulferien bekommen einen gelben Rahmen
                let tc = Color32::WHITE;
                if di.ferien.is_some() {
                    painter.rect_stroke(cell.expand(0.4), CornerRadius::same(8), Stroke::new(1.8, FERIEN), StrokeKind::Outside);
                }
                paint_day(&painter, cell, 7.0, di.handover_from.map(|p| colors[p.idx()]), base);
                cells.push((cell, di.date));
                let is_hover = pointer.is_some_and(|p| cell.contains(p));
                if is_hover {
                    hovered = Some(di.date);
                }
                if self.selected.contains(&di.date) {
                    painter.rect_stroke(cell.expand(1.0), CornerRadius::same(8), Stroke::new(2.5, ACCENT), StrokeKind::Outside);
                } else if is_hover {
                    painter.rect_stroke(cell, CornerRadius::same(7), Stroke::new(2.0, Color32::from_black_alpha(90)), StrokeKind::Inside);
                }
                if di.conflict.is_some() {
                    painter.rect_stroke(cell, CornerRadius::same(7), Stroke::new(2.0, RED), StrokeKind::Inside);
                }
                if di.date == today {
                    painter.rect_stroke(cell.shrink(2.5), CornerRadius::same(5), Stroke::new(1.5, Color32::WHITE), StrokeKind::Inside);
                }
                let strong = di.feiertag.is_some() || di.date.weekday() == Weekday::Sun;
                painter.text(cell.center(), Align2::CENTER_CENTER, di.date.day().to_string(), if strong { bold(12.5) } else { FontId::proportional(12.5) }, tc);
                if !di.birthdays.is_empty() {
                    let c = Pos2::new(cell.right() - 5.0, cell.top() + 5.0);
                    painter.circle_filled(c, 3.8, Color32::WHITE);
                    painter.circle_filled(c, 2.6, GOLD);
                }
                if di.feiertag.is_some() {
                    let c = Pos2::new(cell.left() + 5.0, cell.top() + 5.0);
                    painter.circle_filled(c, 3.6, Color32::WHITE);
                    painter.circle_filled(c, 2.4, GREEN);
                }
                if !di.appointments.is_empty() {
                    let br = Rect::from_center_size(Pos2::new(cell.center().x, cell.bottom() - 4.0), Vec2::new(cell.width() * 0.5, 2.2));
                    painter.rect_filled(br, CornerRadius::same(1), Color32::WHITE);
                }
                if matches!(di.reason, model::Reason::Manual) {
                    painter.circle_filled(Pos2::new(cell.left() + 5.0, cell.bottom() - 5.0), 2.5, Color32::WHITE);
                }
                if let Some(v) = di.visit {
                    // Tagesbesuch: kleines Band oben in der Farbe des anderen Elternteils
                    let band = Rect::from_center_size(Pos2::new(cell.center().x, cell.top() + 4.0), Vec2::new(cell.width() * 0.5, 5.0));
                    painter.rect_filled(band, CornerRadius::same(3), Color32::WHITE);
                    painter.rect_filled(band.shrink(1.2), CornerRadius::same(2), colors[v.who.idx()]);
                }
                if di.handover_from.is_some() && self.plan.handover_times.contains_key(&di.date) {
                    // kleine Uhr: eigene Übergabezeit
                    let c = Pos2::new(cell.right() - 5.5, cell.bottom() - 5.5);
                    painter.circle_filled(c, 3.8, Color32::WHITE);
                    painter.line_segment([c, c + Vec2::new(0.0, -2.4)], Stroke::new(1.1, INK));
                    painter.line_segment([c, c + Vec2::new(1.8, 0.0)], Stroke::new(1.1, INK));
                }
            }
        }
        self.hovered = hovered;
        let day_at = |p: Pos2| cells.iter().find(|(r, _)| r.expand(1.5).contains(p)).map(|(_, d)| *d);
        let mods = ui.input(|i| i.modifiers);
        let add = mods.command || mods.ctrl || mods.mac_cmd;
        // Ziehen: Zeitraum vom Starttag bis zum Tag unter der Maus
        if resp.drag_started() {
            let origin = ui.input(|i| i.pointer.press_origin());
            self.drag_start = origin.and_then(day_at);
            self.drag_base = if add { self.selected.clone() } else { Default::default() };
        }
        if resp.dragged() {
            if let (Some(a), Some(b)) = (self.drag_start, hovered) {
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                let mut sel = self.drag_base.clone();
                let mut d = lo;
                while d <= hi {
                    sel.insert(d);
                    d += Duration::days(1);
                }
                self.selected = sel;
                self.sel_anchor = Some(a);
            }
        }
        if resp.drag_stopped() {
            self.drag_start = None;
        }
        if resp.clicked() {
            if let Some(h) = hovered {
                if mods.shift && self.sel_anchor.is_some() {
                    // Shift-Klick: Zeitraum ab dem zuletzt angeklickten Tag
                    let a = self.sel_anchor.unwrap();
                    let (lo, hi) = if a <= h { (a, h) } else { (h, a) };
                    if !add {
                        self.selected.clear();
                    }
                    let mut d = lo;
                    while d <= hi {
                        self.selected.insert(d);
                        d += Duration::days(1);
                    }
                } else if add {
                    // ⌘/Strg-Klick: Tag hinzufügen oder entfernen
                    if !self.selected.remove(&h) {
                        self.selected.insert(h);
                    }
                    self.sel_anchor = Some(h);
                } else {
                    let only_this = self.selected.len() == 1 && self.selected.contains(&h);
                    self.selected.clear();
                    if !only_this {
                        self.selected.insert(h);
                    }
                    self.sel_anchor = Some(h);
                }
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.selected.clear();
        }
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    // ------------------------------------------------------------ Wechselmodell

    fn pattern_page(&mut self, ui: &mut Ui) {
        let names = self.names();
        let colors = self.colors();
        let (na, nb) = (names[0].clone(), names[1].clone());
        {
            card(ui, |ui| {
                card_title(ui, "Vorlagen");
                hint(ui, &format!("Ein Klick setzt den Rhythmus. „{nb}“ ist die Person mit den markierten Tagen – tauschen geht unten."));
                ui.add_space(6.0);
                let presets: Vec<(String, Vec<P>)> = vec![
                    (format!("Jedes 2. Wochenende Do–So bei {nb}"), model::pattern_every_other(3, 3)),
                    (format!("Jedes 2. Wochenende Fr–So bei {nb}"), model::pattern_every_other(4, 2)),
                    (format!("Jedes 2. WE Fr–Mo + Mittwoch bei {nb}"), {
                        let mut v = model::pattern_every_other(4, 3);
                        v[2] = P::B;
                        v[9] = P::B;
                        v
                    }),
                    ("Wechselmodell 7/7 (Wechsel am Freitag)".into(), model::pattern_every_other(4, 7)),
                    ("Wechselmodell 2-2-3".into(), vec![P::A, P::A, P::B, P::B, P::A, P::A, P::A, P::B, P::B, P::A, P::A, P::B, P::B, P::B]),
                    ("Wechselmodell 2-2-5-5".into(), vec![P::A, P::A, P::B, P::B, P::A, P::A, P::A, P::A, P::A, P::B, P::B, P::B, P::B, P::B]),
                ];
                for (name, pat) in presets {
                    let share = pat.iter().filter(|p| **p == P::B).count() as f32 * 100.0 / pat.len() as f32;
                    let on = self.plan.pattern == pat;
                    let fr = Frame::new()
                        .fill(if on { tint(ACCENT, 0.88) } else { Color32::from_rgb(248, 248, 252) })
                        .stroke(Stroke::new(if on { 1.5 } else { 1.0 }, if on { ACCENT } else { LINE }))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(RichText::new(&name).font(bold(14.0)));
                                    ui.label(RichText::new(format!("{na} {:.0} % · {nb} {:.0} %", 100.0 - share, share)).size(12.0).color(MUTED));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    mini_pattern(ui, &pat, &colors);
                                });
                            });
                        });
                    let r = ui.interact(fr.response.rect, Id::new(("preset", &name)), Sense::click());
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.plan.pattern = pat.clone();
                        self.target_pct = share;
                    }
                }
            });
            ui.add_space(12.0);
            card(ui, |ui| {
                card_title(ui, "Nach Prozent aufteilen");
                hint(ui, &format!("Wähle, wie viel Zeit die Kinder bei {nb} verbringen. Der Block beginnt am Freitag der ersten Woche."));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.style_mut().spacing.slider_width = (ui.available_width() - 150.0).max(120.0);
                    ui.add(egui::Slider::new(&mut self.target_pct, 0.0..=100.0).suffix(" %").step_by(1.0));
                });
                let k = (self.target_pct / 100.0 * 14.0).round() as usize;
                let real = k as f32 * 100.0 / 14.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("≈ {k} von 14 Nächten bei {nb} ({real:.0} %)")).size(13.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Übernehmen").clicked() {
                            self.plan.pattern = model::pattern_every_other(4, k);
                        }
                    });
                });
            });
        }
    }

    fn pattern_page_right(&mut self, ui: &mut Ui) {
        let names = self.names();
        let colors = self.colors();
        card(ui, |ui| {
            card_title(ui, "Dein Rhythmus");
            hint(ui, "Jedes Feld ist eine Nacht ab der Übergabezeit, geteilte Felder sind Übergabetage. Klicke ein Feld, um es zu tauschen.");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Länge:");
                for w in 1..=4usize {
                    let on = self.plan.pattern.len() == w * 7;
                    if ui.selectable_label(on, format!("{w} {}", if w == 1 { "Woche" } else { "Wochen" })).clicked() && !on {
                        let old = self.plan.pattern.clone();
                        self.plan.pattern = (0..w * 7).map(|i| if old.is_empty() { P::A } else { old[i % old.len()] }).collect();
                    }
                }
            });
            ui.add_space(6.0);
            let weeks = self.plan.pattern.len().div_ceil(7);
            let cw = ((ui.available_width() - 70.0) / 7.0).min(64.0);
            ui.horizontal(|ui| {
                ui.add_space(64.0);
                for wd in ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"] {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(cw - 4.0, 16.0), Sense::hover());
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, wd, FontId::proportional(12.0), MUTED);
                }
            });
            for w in 0..weeks {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::new(60.0, 44.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, format!("Woche {}", w + 1), FontId::proportional(12.5), MUTED);
                    for dd in 0..7 {
                        let i = w * 7 + dd;
                        if i >= self.plan.pattern.len() {
                            break;
                        }
                        let p = self.plan.pattern[i];
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(cw - 4.0, 44.0), Sense::click());
                        let col = colors[p.idx()];
                        let n = self.plan.pattern.len();
                        let prev = self.plan.pattern[(i + n - 1) % n];
                        let hov = |c: Color32| if resp.hovered() { tint(c, 0.15) } else { c };
                        paint_day(ui.painter(), r, 10.0, (prev != p).then(|| hov(colors[prev.idx()])), hov(col));
                        let initial: String = names[p.idx()].chars().take(1).collect();
                        if prev != p {
                            // Übergabetag: bisheriger Elternteil oben links, neuer unten rechts
                            let before: String = names[prev.idx()].chars().take(1).collect();
                            let d = Vec2::new(r.width() * 0.24, r.height() * 0.22);
                            ui.painter().text(r.center() - d, Align2::CENTER_CENTER, before, bold(13.0), Color32::WHITE);
                            ui.painter().text(r.center() + d, Align2::CENTER_CENTER, initial, bold(13.0), Color32::WHITE);
                        } else {
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, bold(15.0), Color32::WHITE);
                        }
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            self.plan.pattern[i] = p.other();
                        }
                    }
                });
            }
            ui.add_space(6.0);
            let sb = self.plan.pattern_share_b() * 100.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} {:.0} %  ·  {} {:.0} %", names[0], 100.0 - sb, names[1], sb)).font(bold(14.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("⇄ Rollen tauschen").clicked() {
                        for p in self.plan.pattern.iter_mut() {
                            *p = p.other();
                        }
                    }
                });
            });
            let n = self.plan.pattern.len().max(1);
            let cnt_b = self.plan.pattern.iter().filter(|p| **p == P::B).count() as u32;
            split_bar(ui, [n as u32 - cnt_b, cnt_b], &colors, 8.0);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Woche 1 beginnt am");
                let mut a = self.plan.anchor;
                if date_edit(ui, Id::new("anchor"), &mut a) {
                    self.plan.anchor = model::monday_of(a);
                }
                hint(ui, &format!("(Montag, {})", self.plan.anchor.format("%d.%m.%Y")));
            });
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            card_title(ui, "Übergabe");
            hint(ui, "Standard-Uhrzeit für jeden Wechsel – sie steht auch im PDF und im Apple-Kalender.");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Übergabe um");
                ui.add(egui::DragValue::new(&mut self.plan.handover_h).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as u32)));
                ui.label(":");
                ui.add(egui::DragValue::new(&mut self.plan.handover_m).range(0..=55).speed(0.3).custom_formatter(|v, _| format!("{:02}", v as u32)));
                ui.label("Uhr");
                for (h, m, l) in [(8, 0, "08:00 Schule"), (15, 0, "15:00"), (18, 0, "18:00")] {
                    if ui.small_button(l).clicked() {
                        self.plan.handover_h = h;
                        self.plan.handover_m = m;
                    }
                }
            });
        });
    }

    // ------------------------------------------------------------ Ferien

    fn ferien_page(&mut self, ui: &mut Ui, days: &[DayInfo]) {
        let names = self.names();
        let colors = self.colors();
        let year = self.year;
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                card(ui, |ui| {
                    card_title(ui, "Regeln für die Ferien");
                    hint(ui, "„Beginnt“ gilt für gerade Jahre. Mit „jährlich wechseln“ startet im nächsten Jahr der andere Elternteil.");
                    ui.add_space(6.0);
                    for cat in Category::ALL {
                        let rule = &mut self.plan.holiday_rules[cat.idx()];
                        Frame::new().fill(Color32::from_rgb(248, 248, 252)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(cat.name()).font(bold(14.5)));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    egui::ComboBox::from_id_salt(("mode", cat.idx())).width(190.0).selected_text(rule.mode.name()).show_ui(ui, |ui| {
                                        for m in HolidayMode::ALL {
                                            ui.selectable_value(&mut rule.mode, m, m.name());
                                        }
                                    });
                                });
                            });
                            if rule.mode != HolidayMode::Normal {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(if rule.mode == HolidayMode::Whole { "Bei" } else { "Beginnt" }).size(13.0).color(MUTED));
                                    ui.push_id(("first", cat.idx()), |ui| {
                                        parent_pick(ui, &names, &colors, &mut rule.first);
                                    });
                                    ui.checkbox(&mut rule.alternate_yearly, "jährlich wechseln");
                                });
                                let f = rule.first_in(year);
                                let txt = match rule.mode {
                                    HolidayMode::Halves => format!("{year}: erste Hälfte bei {}, zweite bei {}", names[f.idx()], names[f.other().idx()]),
                                    HolidayMode::Weeks => format!("{year}: erste Woche bei {}, dann im Wechsel", names[f.idx()]),
                                    HolidayMode::Whole => format!("{year}: komplett bei {}", names[f.idx()]),
                                    HolidayMode::Normal => String::new(),
                                };
                                hint(ui, &txt);
                            }
                        });
                    }
                });
            }
            {
                let ui = &mut cols[1];
                let mut list = self.plan.ferien();
                let custom = self.plan.custom_ferien.contains_key(self.plan.bundesland.code());
                let mut changed = false;
                let mut remove = None;
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        card_title(ui, &format!("Ferien {} {year}", self.plan.bundesland.name()));
                    });
                    hint(ui, if custom { "Von dir angepasst." } else { "Quelle: schulferien.org (Stand Dezember 2026). Termine lassen sich anpassen." });
                    ui.add_space(6.0);
                    for (i, per) in list.iter_mut().enumerate() {
                        if per.start.year() != year && per.end.year() != year {
                            continue;
                        }
                        let a = days.iter().filter(|d| per.contains(d.date) && d.who == P::A).count();
                        let b = days.iter().filter(|d| per.contains(d.date) && d.who == P::B).count();
                        ui.push_id(("fer", i), |ui| {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::new(6.0, 28.0), Sense::hover());
                                ui.painter().rect_filled(r, CornerRadius::same(3), ACCENT);
                                egui::ComboBox::from_id_salt("cat").width(140.0).selected_text(per.cat.name()).show_ui(ui, |ui| {
                                    for c in Category::ALL {
                                        if ui.selectable_value(&mut per.cat, c, c.name()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                                changed |= date_edit(ui, Id::new(("fs", i, year)), &mut per.start);
                                ui.label("–");
                                changed |= date_edit(ui, Id::new(("fe", i, year)), &mut per.end);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("✖").on_hover_text("Entfernen").clicked() {
                                        remove = Some(i);
                                    }
                                    ui.label(RichText::new(format!("{} {a} · {} {b}", names[0], names[1])).size(12.0).color(MUTED));
                                });
                            });
                        });
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("✚ Ferien hinzufügen").clicked() {
                            list.push(Period { cat: Category::Sommer, start: model::d(year, 7, 1), end: model::d(year, 7, 14) });
                            changed = true;
                        }
                        if custom && ui.button("↺ Auf schulferien.org-Stand zurücksetzen").clicked() {
                            self.plan.custom_ferien.remove(self.plan.bundesland.code());
                        }
                    });
                });
                if let Some(i) = remove {
                    list.remove(i);
                    changed = true;
                }
                if changed {
                    self.plan.custom_ferien.insert(self.plan.bundesland.code().to_string(), list);
                }
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, &format!("Feiertage {year}"));
                    let ft = holidays::feiertage(self.plan.bundesland, year);
                    egui::Grid::new("ft").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
                        for (d, n) in ft {
                            ui.label(RichText::new(d.format("%d.%m.").to_string()).size(13.0).color(MUTED));
                            ui.label(RichText::new(n).size(13.0));
                            ui.end_row();
                        }
                    });
                });
            }
        });
    }

    // ------------------------------------------------------------ Termine

    fn termine_page(&mut self, ui: &mut Ui) {
        let names = self.names();
        let colors = self.colors();
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                card(ui, |ui| {
                    card_title(ui, "Neuer fester Termin");
                    hint(ui, "Ist ein Elternteil verhindert, sind die Kinder automatisch beim anderen. „Mit Kindern“ heißt: die Kinder sind in dieser Zeit sicher bei diesem Elternteil.");
                    ui.add_space(6.0);
                    let na = &mut self.new_apt;
                    egui::Grid::new("newapt").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        ui.label("Wer");
                        parent_pick(ui, &names, &colors, &mut na.parent);
                        ui.end_row();
                        ui.label("Was");
                        ui.add(egui::TextEdit::singleline(&mut na.title).hint_text("z. B. Dienstreise, Spätschicht, Urlaub").desired_width(280.0));
                        ui.end_row();
                        ui.label("Art");
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut na.kind, AptKind::Busy, "Verhindert");
                            ui.selectable_value(&mut na.kind, AptKind::WithKids, "Mit Kindern");
                        });
                        ui.end_row();
                        ui.label("Von");
                        ui.horizontal(|ui| {
                            if date_edit(ui, Id::new("na_s"), &mut na.start) && na.end < na.start {
                                na.end = na.start;
                            }
                            ui.label("bis");
                            date_edit(ui, Id::new("na_e"), &mut na.end);
                        });
                        ui.end_row();
                        ui.label("Wiederholen");
                        ui.horizontal(|ui| {
                            for r in Repeat::ALL {
                                ui.selectable_value(&mut na.repeat, r, r.name());
                            }
                        });
                        ui.end_row();
                        if na.repeat != Repeat::Once {
                            ui.label("Bis");
                            date_edit(ui, Id::new("na_u"), &mut na.until);
                            ui.end_row();
                        }
                    });
                    ui.add_space(8.0);
                    if primary_button(ui, "✚ Termin hinzufügen").clicked() {
                        let title = if na.title.trim().is_empty() { "Termin".to_string() } else { na.title.trim().to_string() };
                        self.plan.appointments.push(Appointment {
                            parent: na.parent,
                            title,
                            start: na.start,
                            end: na.end.max(na.start),
                            kind: na.kind,
                            repeat: na.repeat,
                            until: na.until,
                        });
                        na.title.clear();
                    }
                });
            }
            {
                let ui = &mut cols[1];
                card(ui, |ui| {
                    card_title(ui, &format!("Eingetragene Termine ({})", self.plan.appointments.len()));
                    if self.plan.appointments.is_empty() {
                        hint(ui, "Noch keine Termine.");
                    }
                    let mut remove = None;
                    for (i, a) in self.plan.appointments.iter_mut().enumerate() {
                        ui.push_id(("apt", i), |ui| {
                            Frame::new().fill(Color32::from_rgb(248, 248, 252)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(6.0, 26.0), Sense::hover());
                                    ui.painter().rect_filled(r, CornerRadius::same(3), colors[a.parent.idx()]);
                                    ui.add(egui::TextEdit::singleline(&mut a.title).desired_width(170.0).font(bold(14.0)));
                                    ui.label(RichText::new(&names[a.parent.idx()]).size(13.0).color(MUTED));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("✖").on_hover_text("Löschen").clicked() {
                                            remove = Some(i);
                                        }
                                        egui::ComboBox::from_id_salt("kind")
                                            .width(110.0)
                                            .selected_text(if a.kind == AptKind::Busy { "Verhindert" } else { "Mit Kindern" })
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut a.kind, AptKind::Busy, "Verhindert");
                                                ui.selectable_value(&mut a.kind, AptKind::WithKids, "Mit Kindern");
                                            });
                                    });
                                });
                                ui.horizontal(|ui| {
                                    date_edit(ui, Id::new(("as", i)), &mut a.start);
                                    ui.label("–");
                                    date_edit(ui, Id::new(("ae", i)), &mut a.end);
                                    egui::ComboBox::from_id_salt("rep").width(120.0).selected_text(a.repeat.name()).show_ui(ui, |ui| {
                                        for r in Repeat::ALL {
                                            ui.selectable_value(&mut a.repeat, r, r.name());
                                        }
                                    });
                                    if a.repeat != Repeat::Once {
                                        ui.label("bis");
                                        date_edit(ui, Id::new(("au", i)), &mut a.until);
                                    }
                                });
                            });
                        });
                        ui.add_space(2.0);
                    }
                    if let Some(i) = remove {
                        self.plan.appointments.remove(i);
                    }
                });
            }
        });
    }

    // ------------------------------------------------------------ Familie

    fn familie_page(&mut self, ui: &mut Ui) {
        let names = self.names();
        let colors = self.colors();
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                card(ui, |ui| {
                    card_title(ui, "Eltern");
                    for p in [P::A, P::B] {
                        let par = &mut self.plan.parents[p.idx()];
                        ui.push_id(("par", p.idx()), |ui| {
                            ui.horizontal(|ui| {
                                ui.color_edit_button_srgb(&mut par.color);
                                ui.add(egui::TextEdit::singleline(&mut par.name).desired_width(140.0).font(bold(15.0)));
                                ui.label(RichText::new("Geburtstag").size(13.0).color(MUTED));
                                let mut has = par.birthday.is_some();
                                if ui.checkbox(&mut has, "").changed() {
                                    par.birthday = if has { Some(model::d(1985, 1, 1)) } else { None };
                                }
                                if let Some(b) = par.birthday.as_mut() {
                                    date_edit(ui, Id::new(("pb", p.idx())), b);
                                }
                            });
                        });
                    }
                    hint(ui, "Der Name erscheint überall – auch als „Kids bei …“ im Kalender.");
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Kinder");
                    let mut remove = None;
                    for (i, c) in self.plan.children.iter_mut().enumerate() {
                        ui.push_id(("kid", i), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("🎂").color(GOLD));
                                ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(140.0).font(bold(15.0)));
                                ui.label(RichText::new("geboren am").size(13.0).color(MUTED));
                                date_edit(ui, Id::new(("kb", i)), &mut c.birthday);
                                let age = self.year - c.birthday.year();
                                ui.label(RichText::new(format!("wird {age}")).size(13.0).color(MUTED));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("✖").clicked() {
                                        remove = Some(i);
                                    }
                                });
                            });
                        });
                    }
                    if let Some(i) = remove {
                        self.plan.children.remove(i);
                    }
                    if ui.button("✚ Kind hinzufügen").clicked() {
                        self.plan.children.push(Child { name: format!("Kind {}", self.plan.children.len() + 1), birthday: model::d(2018, 6, 1) });
                    }
                });
            }
            {
                let ui = &mut cols[1];
                card(ui, |ui| {
                    card_title(ui, "Geburtstage der Kinder");
                    hint(ui, "Wo verbringen die Kinder ihren eigenen Geburtstag?");
                    ui.add_space(4.0);
                    for m in ChildBdayMode::ALL {
                        let label = match m {
                            ChildBdayMode::Alternate => "Jedes Jahr abwechselnd".to_string(),
                            ChildBdayMode::AlwaysA => format!("Immer bei {}", names[0]),
                            ChildBdayMode::AlwaysB => format!("Immer bei {}", names[1]),
                            ChildBdayMode::Normal => "Kein Sonderfall – normaler Plan".to_string(),
                        };
                        ui.radio_value(&mut self.plan.child_bday, m, label);
                    }
                    if self.plan.child_bday == ChildBdayMode::Alternate {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("In geraden Jahren bei").size(13.0).color(MUTED));
                            parent_pick(ui, &names, &colors, &mut self.plan.child_bday_first);
                        });
                    }
                    ui.add_space(6.0);
                    for c in &self.plan.children {
                        let bd = NaiveDate::from_ymd_opt(self.year, c.birthday.month(), c.birthday.day()).unwrap_or(c.birthday);
                        let who = self.plan.compute(bd, bd).first().map(|d| d.who).unwrap_or(P::A);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 5.0, colors[who.idx()]);
                            ui.label(RichText::new(format!("{}: {} – bei {}", c.name, long_date(bd), names[who.idx()])).size(13.0));
                        });
                    }
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Geburtstage der Eltern & Feiertage");
                    ui.checkbox(&mut self.plan.parent_bday, "Kinder sind am Geburtstag eines Elternteils bei diesem Elternteil");
                    ui.checkbox(
                        &mut self.plan.mother_father_day,
                        format!("Muttertag bei {}, Vatertag (Christi Himmelfahrt) bei {}", names[0], names[1]),
                    );
                    hint(ui, "Feste Termine und Änderungen von Hand haben trotzdem Vorrang.");
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "So entscheidet der Plan");
                    for (i, t) in [
                        "Wechselmodell (Alltag)",
                        "Ferienregeln",
                        "Geburtstage, Mutter- und Vatertag",
                        "Feste Termine der Eltern",
                        "Von Hand geänderte Tage",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 11.0, tint(ACCENT, 0.82));
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, (i + 1).to_string(), bold(12.0), ACCENT);
                            ui.label(RichText::new(*t).size(13.5));
                        });
                    }
                    hint(ui, "Weiter unten in der Liste gewinnt.");
                });
            }
        });
    }

    // ------------------------------------------------------------ Export

    fn export_page(&mut self, ui: &mut Ui, days: &[DayInfo], all: &[DayInfo]) {
        let names = self.names();
        let colors = self.colors();
        let year = self.year;
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                card(ui, |ui| {
                    card_title(ui, "Überblick als PDF");
                    hint(ui, "Zwei Seiten im Querformat: der ganze Jahreskalender in Farbe und eine Auswertung mit Prozenten, Ferien, Geburtstagen und Terminen – zum Ausdrucken oder Teilen.");
                    ui.add_space(8.0);
                    pdf_preview(ui, days, &colors, year);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, &format!("PDF {year} speichern …")).clicked() {
                            let bytes = export::pdf(&self.plan, year);
                            let dlg = rfd::FileDialog::new().set_file_name(format!("Kinder-Kalender-{year}.pdf")).add_filter("PDF", &["pdf"]);
                            self.start_dialog(ui.ctx(), DialogJob::SavePdf(bytes), dlg, true);
                        }
                        if ui.button("Vorschau öffnen").clicked() {
                            let f = std::env::temp_dir().join(format!("Kinder-Kalender-{year}.pdf"));
                            let bytes = export::pdf(&self.plan, year);
                            self.write_file(f.clone(), &bytes, "Vorschau erstellt");
                            open_file(&f);
                        }
                    });
                });
            }
            {
                let ui = &mut cols[1];
                card(ui, |ui| {
                    card_title(ui, "Apple Kalender (iCal)");
                    hint(ui, "Erzeugt Termine wie „Kids bei Mama“ von Übergabe zu Übergabe. Funktioniert auch mit Google und Outlook.");
                    ui.add_space(6.0);
                    let handover_label = format!("Mit Übergabe {} Uhr", self.plan.handover());
                    egui::Grid::new("ical").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        ui.label("Titel");
                        ui.vertical(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.plan.ical_title).desired_width(220.0));
                            hint(ui, "{name} wird durch den Namen ersetzt");
                        });
                        ui.end_row();
                        ui.label("Zeit");
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.plan.ical_all_day, false, handover_label.clone());
                            ui.selectable_value(&mut self.plan.ical_all_day, true, "Ganztägig");
                        });
                        ui.end_row();
                        ui.label("Für wen");
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.ical_only, None, "Beide");
                            ui.selectable_value(&mut self.ical_only, Some(P::A), format!("nur {}", names[0]));
                            ui.selectable_value(&mut self.ical_only, Some(P::B), format!("nur {}", names[1]));
                        });
                        ui.end_row();
                        ui.label("Erinnerung");
                        ui.add_enabled(!self.plan.ical_all_day, egui::Checkbox::new(&mut self.plan.ical_alarm, "1 Stunde vor jeder Übergabe"));
                        ui.end_row();
                    });
                    ui.add_space(6.0);
                    let blocks = model::blocks(all);
                    let shown: Vec<_> = blocks.iter().filter(|b| self.ical_only.is_none_or(|o| o == b.2)).collect();
                    let range = if self.plan.include_next_january { format!("{year} + Januar {}", year + 1) } else { format!("im Jahr {year}") };
                    ui.label(RichText::new(format!("{} Termine {range} – Vorschau:", shown.len())).size(13.0).color(MUTED));
                    for b in shown.iter().take(5) {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(6.0, 20.0), Sense::hover());
                            ui.painter().rect_filled(r, CornerRadius::same(3), colors[b.2.idx()]);
                            ui.label(RichText::new(self.plan.ical_title.replace("{name}", &names[b.2.idx()])).font(bold(13.5)));
                            let end = b.1;
                            let t = if self.plan.ical_all_day {
                                format!("{} – {}", b.0.format("%d.%m."), (end - Duration::days(1)).format("%d.%m."))
                            } else {
                                format!("{} {} – {} {}", b.0.format("%d.%m."), self.plan.handover_at(b.0), end.format("%d.%m."), self.plan.handover_at(end))
                            };
                            ui.label(RichText::new(t).size(13.0).color(MUTED));
                        });
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "In Apple Kalender öffnen").clicked() {
                            let text = export::ical(&self.plan, all, self.ical_only);
                            let f = std::env::temp_dir().join(format!("Kinder-Kalender-{year}.ics"));
                            self.write_file(f.clone(), text.as_bytes(), "Kalenderdatei an Apple Kalender übergeben");
                            open_file(&f);
                        }
                        if ui.button(".ics speichern …").clicked() {
                            let text = export::ical(&self.plan, all, self.ical_only);
                            let dlg = rfd::FileDialog::new().set_file_name(format!("Kinder-Kalender-{year}.ics")).add_filter("Kalender", &["ics"]);
                            self.start_dialog(ui.ctx(), DialogJob::SaveIcs(text), dlg, true);
                        }
                    });
                    hint(ui, "Tipp: In Apple Kalender beim Import einen eigenen Kalender „Kinder“ wählen – dann lässt er sich später leicht ersetzen.");
                });
            }
        });
        if let Some((msg, ok)) = self.status.clone() {
            ui.add_space(12.0);
            Frame::new()
                .fill(if ok { Color32::from_rgb(232, 248, 240) } else { Color32::from_rgb(253, 236, 236) })
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if ok { "✔" } else { "⚠" }).color(if ok { GREEN } else { RED }));
                        ui.label(&msg);
                        if let Some(f) = self.last_file.clone() {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Im Finder zeigen").clicked() {
                                    reveal_file(&f);
                                }
                            });
                        }
                    });
                });
        }
    }

    // ------------------------------------------------------------ Gemeinsam planen

    fn share_page(&mut self, ui: &mut Ui) {
        let names = self.names();
        let colors = self.colors();
        if let Some((msg, ok)) = self.share_status.clone() {
            Frame::new()
                .fill(if ok { Color32::from_rgb(232, 248, 240) } else { Color32::from_rgb(253, 236, 236) })
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if ok { "✔" } else { "⚠" }).color(if ok { GREEN } else { RED }));
                        ui.label(&msg);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✖").clicked() {
                                self.share_status = None;
                            }
                        });
                    });
                });
            ui.add_space(12.0);
        }
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                card(ui, |ui| {
                    card_title(ui, "Wer bist du?");
                    hint(ui, "Nur für diesen Computer. Damit steht im Verlauf, wer etwas geändert hat, und deine Zustimmung wird dir zugeordnet.");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Ich bin");
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for p in [P::A, P::B] {
                            if pill(ui, &names[p.idx()], colors[p.idx()], self.local.me == Some(p)).clicked() {
                                self.local.me = Some(p);
                                model::save_local(&self.local);
                            }
                        }
                    });
                    if self.local.me.is_none() {
                        hint(ui, "Bitte einmal auswählen.");
                    }
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Gemeinsame Datei – automatisch abgleichen");
                    hint(ui, "Legt den Plan in einen Ordner, den ihr beide seht: einen geteilten iCloud-Drive-Ordner, Dropbox, Google Drive oder OneDrive. Beide öffnen dieselbe Datei – Änderungen der anderen Seite erscheinen nach wenigen Sekunden von selbst.");
                    ui.add_space(6.0);
                    for (i, t) in [
                        "Einen Ordner anlegen und für die andere Person freigeben (z. B. in iCloud Drive: Rechtsklick → Teilen).",
                        "Hier „Gemeinsame Datei anlegen …“ wählen und die Datei in diesem Ordner speichern.",
                        "Die andere Person installiert Kinder Kalender und wählt „Gemeinsame Datei öffnen …“.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 11.0, tint(ACCENT, 0.82));
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, (i + 1).to_string(), bold(12.0), ACCENT);
                            ui.add(egui::Label::new(RichText::new(*t).size(13.5)).wrap());
                        });
                    }
                    ui.add_space(8.0);
                    if let Some(sp) = self.local.shared_path.clone() {
                        Frame::new().fill(tint(ACCENT, 0.9)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("👥 Verbunden mit gemeinsamer Datei").font(bold(14.0)).color(ACCENT));
                            ui.add(egui::Label::new(RichText::new(sp.display().to_string()).size(12.0).color(MUTED)).wrap());
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button("Im Finder zeigen").clicked() {
                                reveal_file(&sp);
                            }
                            if ui.button("Verbindung trennen").on_hover_text("Der aktuelle Stand bleibt auf diesem Computer erhalten.").clicked() {
                                let _ = model::save(&self.plan);
                                self.local.shared_path = None;
                                model::save_local(&self.local);
                                self.file_mtime = None;
                                self.share_status = Some(("Getrennt. Der Plan wird wieder nur auf diesem Computer gespeichert.".into(), true));
                            }
                        });
                    } else {
                        ui.horizontal(|ui| {
                            if primary_button(ui, "Gemeinsame Datei anlegen …").clicked() {
                                let mut dlg = rfd::FileDialog::new().set_file_name("Kinder-Kalender.kinderplan").add_filter("Kinder-Kalender-Plan", &["kinderplan"]);
                                if let Some(icloud) = dirs::home_dir().map(|h| h.join("Library/Mobile Documents/com~apple~CloudDocs")) {
                                    if icloud.exists() {
                                        dlg = dlg.set_directory(icloud);
                                    }
                                }
                                self.start_dialog(ui.ctx(), DialogJob::ShareCreate, dlg, true);
                            }
                            if ui.button("Gemeinsame Datei öffnen …").clicked() {
                                let dlg = rfd::FileDialog::new().add_filter("Kinder-Kalender-Plan", &["kinderplan", "json"]);
                                self.start_dialog(ui.ctx(), DialogJob::ShareOpen, dlg, false);
                            }
                        });
                    }
                    hint(ui, "Tipp: Nicht gleichzeitig an derselben Stelle ändern – wer zuletzt speichert, gewinnt.");
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Ohne gemeinsamen Ordner");
                    hint(ui, "Den Plan als Datei per E-Mail, Messenger oder AirDrop schicken. Die andere Person übernimmt ihn, ändert etwas und schickt ihn zurück.");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("📤 Plan als Datei senden …").clicked() {
                            let y = self.year;
                            let dlg = rfd::FileDialog::new().set_file_name(format!("Kinder-Kalender-{y}.kinderplan")).add_filter("Kinder-Kalender-Plan", &["kinderplan"]);
                            self.start_dialog(ui.ctx(), DialogJob::SendPlan, dlg, true);
                        }
                        if ui.button("📥 Erhaltenen Plan übernehmen …").clicked() {
                            let dlg = rfd::FileDialog::new().add_filter("Kinder-Kalender-Plan", &["kinderplan", "json"]);
                            self.start_dialog(ui.ctx(), DialogJob::ImportPlan, dlg, false);
                        }
                    });
                    ui.add_space(4.0);
                    hint(ui, "Nur zum Ansehen? Unter „PDF & Kalender“ gibt es das PDF und Termine für ihren Kalender.");
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Das Programm weitergeben");
                    hint(ui, "Kinder Kalender ist ein eigenständiges Mac-Programm. Einfach per AirDrop, USB-Stick oder Cloud-Ordner schicken. Beim ersten Start: Rechtsklick → „Öffnen“ (oder Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“), weil es nicht aus dem App Store kommt.");
                    ui.add_space(4.0);
                    let bundle = app_bundle();
                    if let Some(b) = bundle {
                        if ui.button("Programm im Finder zeigen").clicked() {
                            reveal_file(&b);
                        }
                    } else {
                        hint(ui, "Die fertige App liegt im Projektordner unter „dist“.");
                    }
                    ui.add_space(4.0);
                    hint(ui, &format!("Open Source · MIT-Lizenz · Version {}", env!("CARGO_PKG_VERSION")));
                });
            }
            {
                let ui = &mut cols[1];
                card(ui, |ui| {
                    card_title(ui, "Gemeinsam bestätigen");
                    hint(ui, "Wenn ihr beide einverstanden seid, stimmt jede Person zu. Ändert sich danach etwas, wird die Zustimmung automatisch als veraltet markiert.");
                    ui.add_space(6.0);
                    let hash = self.plan.content_hash();
                    for p in [P::A, P::B] {
                        let ap = self.plan.approvals[p.idx()].clone();
                        Frame::new().fill(Color32::from_rgb(248, 248, 252)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                ui.painter().circle_filled(r.center(), 6.0, colors[p.idx()]);
                                ui.label(RichText::new(&names[p.idx()]).font(bold(14.5)));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| match &ap {
                                    Some(a) if a.hash == hash => {
                                        ui.label(RichText::new(format!("✔ zugestimmt am {}", a.at)).size(13.0).color(GREEN));
                                    }
                                    Some(a) => {
                                        ui.label(RichText::new(format!("⚠ seit Zustimmung ({}) geändert", a.at)).size(13.0).color(Color32::from_rgb(214, 140, 20)));
                                    }
                                    None => {
                                        ui.label(RichText::new("noch offen").size(13.0).color(MUTED));
                                    }
                                });
                            });
                        });
                        ui.add_space(2.0);
                    }
                    ui.add_space(6.0);
                    if self.plan.both_approved() {
                        Frame::new().fill(Color32::from_rgb(232, 248, 240)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("✔ Der Plan ist von beiden bestätigt").font(bold(15.0)).color(GREEN));
                            hint(ui, "Das steht auch im PDF.");
                        });
                    }
                    match self.local.me {
                        Some(me) => {
                            let mine_ok = self.plan.approved_by(me).is_some();
                            ui.horizontal(|ui| {
                                if !mine_ok {
                                    if primary_button(ui, &format!("Ich ({}) stimme dem Plan zu", names[me.idx()])).clicked() {
                                        let at = chrono::Local::now().format("%d.%m.%Y %H:%M").to_string();
                                        self.plan.approvals[me.idx()] = Some(model::Approval { hash, at });
                                        self.plan.add_log(Some(me), "Plan zugestimmt");
                                    }
                                } else if ui.button("Zustimmung zurückziehen").clicked() {
                                    self.plan.approvals[me.idx()] = None;
                                    self.plan.add_log(Some(me), "Zustimmung zurückgezogen");
                                }
                            });
                        }
                        None => hint(ui, "Wähle links aus, wer du bist, um zuzustimmen."),
                    }
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, "Verlauf");
                    hint(ui, "Wer hat wann was geändert – wird mit dem Plan geteilt.");
                    ui.add_space(4.0);
                    if self.plan.log.is_empty() {
                        hint(ui, "Noch keine Einträge.");
                    }
                    for e in self.plan.log.iter().rev().take(14) {
                        ui.horizontal(|ui| {
                            let col = e.who.map(|w| colors[w.idx()]).unwrap_or(MUTED);
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 5.0, col);
                            let who = e.who.map(|w| names[w.idx()].clone()).unwrap_or_else(|| "Jemand".into());
                            ui.label(RichText::new(who).font(bold(13.5)));
                            ui.label(RichText::new(&e.text).size(13.5));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(&e.at).size(12.0).color(MUTED));
                            });
                        });
                    }
                    if self.plan.log.len() > 14 {
                        hint(ui, &format!("… und {} ältere Einträge", self.plan.log.len() - 14));
                    }
                });
            }
        });
    }

    /// Öffnet einen Speichern-/Öffnen-Dialog außerhalb des Zeichnens.
    fn start_dialog(&mut self, ctx: &egui::Context, job: DialogJob, dlg: rfd::FileDialog, save: bool) {
        if self.dialog.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = if save { dlg.save_file() } else { dlg.pick_file() };
            let _ = tx.send(res);
            ctx.request_repaint();
        });
        self.dialog = Some((job, rx));
    }

    fn poll_dialog(&mut self) {
        let Some((_, rx)) = &self.dialog else { return };
        let res = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => None,
        };
        let (job, _) = self.dialog.take().unwrap();
        let Some(f) = res else { return };
        match job {
            DialogJob::SavePdf(bytes) => self.write_file(f, &bytes, "PDF gespeichert"),
            DialogJob::SaveIcs(text) => self.write_file(f, text.as_bytes(), "Kalenderdatei gespeichert"),
            DialogJob::ShareCreate => {
                self.plan.add_log(self.local.me, "Gemeinsamen Plan angelegt");
                match model::save_to(&self.plan, &f) {
                    Ok(()) => {
                        self.last_saved = serde_json::to_string(&self.plan).unwrap_or_default();
                        self.last_plan = self.plan.clone();
                        self.file_mtime = model::modified(&f);
                        self.local.shared_path = Some(f);
                        model::save_local(&self.local);
                        self.share_status = Some(("Gemeinsame Datei angelegt. Jetzt den Ordner mit der anderen Person teilen.".into(), true));
                    }
                    Err(e) => self.share_status = Some((format!("Konnte nicht speichern: {e}"), false)),
                }
            }
            DialogJob::ShareOpen => match model::load_from(&f) {
                Ok(p) => {
                    let _ = model::save(&self.plan); // eigener Stand bleibt als Sicherung erhalten
                    self.plan = p;
                    self.last_saved = serde_json::to_string(&self.plan).unwrap_or_default();
                    self.last_plan = self.plan.clone();
                    self.file_mtime = model::modified(&f);
                    self.local.shared_path = Some(f);
                    model::save_local(&self.local);
                    self.share_status = Some(("Verbunden – ihr arbeitet jetzt am selben Plan.".into(), true));
                }
                Err(e) => self.share_status = Some((e, false)),
            },
            DialogJob::SendPlan => match model::save_to(&self.plan, &f) {
                Ok(()) => {
                    reveal_file(&f);
                    self.share_status = Some(("Plan gespeichert – die Datei kann jetzt verschickt werden.".into(), true));
                }
                Err(e) => self.share_status = Some((format!("Konnte nicht speichern: {e}"), false)),
            },
            DialogJob::ImportPlan => match model::load_from(&f) {
                Ok(p) => {
                    let who = p.log.last().and_then(|l| l.who).map(|w| p.name(w).to_string());
                    self.plan = p;
                    self.plan.add_log(self.local.me, "Plan aus Datei übernommen");
                    self.share_status = Some((
                        match who {
                            Some(w) => format!("Plan übernommen (zuletzt geändert von {w})."),
                            None => "Plan übernommen.".into(),
                        },
                        true,
                    ));
                }
                Err(e) => self.share_status = Some((e, false)),
            },
        }
    }

    fn write_file(&mut self, f: PathBuf, bytes: &[u8], ok: &str) {
        match std::fs::write(&f, bytes) {
            Ok(()) => {
                self.status = Some((format!("{ok}: {}", f.display()), true));
                self.last_file = Some(f);
            }
            Err(e) => {
                self.status = Some((format!("Konnte nicht speichern: {e}"), false));
                self.last_file = None;
            }
        }
    }
}

fn open_file(f: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(f).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(f).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(f).spawn();
}

/// Das .app-Paket, in dem dieses Programm läuft (falls vorhanden).
fn app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|a| a.extension().is_some_and(|e| e == "app")).map(|p| p.to_path_buf())
}

fn reveal_file(f: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(f).spawn();
    #[cfg(not(target_os = "macos"))]
    if let Some(d) = f.parent() {
        open_file(d);
    }
}

/// Stunden- und Minutenfeld (Minuten in 5er-Schritten); true bei Änderung.
fn time_edit(ui: &mut Ui, h: &mut u32, m: &mut u32) -> bool {
    let a = ui.add(egui::DragValue::new(h).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as u32))).changed();
    ui.label(":");
    let mut mm = *m as f64;
    let b = ui
        .add(egui::DragValue::new(&mut mm).range(0..=55).speed(0.3).custom_formatter(|v, _| format!("{:02}", ((v as u32) / 5) * 5)))
        .changed();
    if b {
        *m = ((mm as u32) / 5) * 5;
    }
    a || b
}

fn selection_help(ui: &mut Ui) {
    let cmd = if cfg!(target_os = "macos") { "⌘" } else { "Strg" };
    for (k, t) in [
        ("Ziehen", "mehrere Tage am Stück"),
        (&*format!("{cmd}-Klick"), "einzelne Tage dazu/weg"),
        ("Shift-Klick", "Zeitraum bis zu diesem Tag"),
        ("Esc", "Auswahl aufheben"),
    ] {
        ui.horizontal(|ui| {
            Frame::new()
                .fill(Color32::from_rgb(240, 241, 248))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(6, 1))
                .show(ui, |ui| {
                    ui.label(RichText::new(k).size(12.0).font(bold(12.0)));
                });
            ui.label(RichText::new(t).size(12.5).color(MUTED));
        });
    }
}

/// Zeichnet eine Tageszelle; an Übergabetagen diagonal geteilt:
/// oben links der Elternteil bis zur Übergabe, unten rechts der ab der Übergabe.
fn paint_day(p: &egui::Painter, r: Rect, radius: f32, before: Option<Color32>, after: Color32) {
    p.rect_filled(r, CornerRadius::same(radius as u8), after);
    let Some(before) = before else { return };
    // Umriss des abgerundeten Rechtecks …
    let rad = radius.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut pts = Vec::new();
    let corners = [
        (Pos2::new(r.right() - rad, r.top() + rad), -90.0f32),
        (Pos2::new(r.right() - rad, r.bottom() - rad), 0.0),
        (Pos2::new(r.left() + rad, r.bottom() - rad), 90.0),
        (Pos2::new(r.left() + rad, r.top() + rad), 180.0),
    ];
    for (c, start) in corners {
        for k in 0..=6 {
            let a = (start + 90.0 * k as f32 / 6.0).to_radians();
            pts.push(c + Vec2::new(a.cos(), a.sin()) * rad);
        }
    }
    // … abgeschnitten an der Diagonale von unten links nach oben rechts (obere linke Hälfte bleibt)
    let (a, b) = (r.left_bottom(), r.right_top());
    let side = |q: Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
    let mut out = Vec::new();
    for i in 0..pts.len() {
        let (p0, p1) = (pts[i], pts[(i + 1) % pts.len()]);
        let (s0, s1) = (side(p0), side(p1));
        if s0 <= 0.0 {
            out.push(p0);
        }
        if (s0 <= 0.0) != (s1 <= 0.0) {
            let t = s0 / (s0 - s1);
            out.push(p0 + (p1 - p0) * t);
        }
    }
    if out.len() >= 3 {
        p.add(egui::Shape::convex_polygon(out, before, Stroke::NONE));
    }
    p.line_segment([a + Vec2::new(1.0, -1.0), b + Vec2::new(-1.0, 1.0)], Stroke::new(1.2, Color32::from_white_alpha(220)));
}

fn legend(ui: &mut Ui, colors: &[Color32; 2], names: &[String; 2], handover: &str) {
    let ho = format!("Übergabetag – Wechsel um {handover} Uhr");
    let ka = format!("Kids bei {}", names[0]);
    let kb = format!("Kids bei {}", names[1]);
    let items: [(&str, u8); 11] = [
        (ka.as_str(), 0),
        (kb.as_str(), 1),
        (ho.as_str(), 6),
        ("Schulferien (gelber Rahmen)", 7),
        ("Geburtstag", 2),
        ("Feiertag", 3),
        ("Fester Termin", 4),
        ("Von Hand festgelegt", 8),
        ("Eigene Übergabezeit", 9),
        ("Tagsüber beim anderen (ohne Nacht)", 10),
        ("Konflikt", 5),
    ];
    for (t, k) in items {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(22.0, 18.0), Sense::hover());
            let p = ui.painter();
            let cell = r.shrink(1.0);
            match k {
                0 => {
                    p.rect_filled(cell, CornerRadius::same(5), colors[0]);
                }
                1 => {
                    p.rect_filled(cell, CornerRadius::same(5), colors[1]);
                }
                2 => {
                    p.circle_filled(r.center(), 4.0, GOLD);
                }
                3 => {
                    p.circle_filled(r.center(), 3.5, GREEN);
                }
                4 => {
                    p.rect_filled(cell, CornerRadius::same(5), Color32::from_rgb(200, 202, 214));
                    p.rect_filled(Rect::from_center_size(Pos2::new(r.center().x, r.bottom() - 4.0), Vec2::new(11.0, 2.2)), CornerRadius::same(1), Color32::WHITE);
                }
                6 => {
                    paint_day(p, cell, 5.0, Some(colors[0]), colors[1]);
                }
                7 => {
                    p.rect_stroke(cell.expand(0.4), CornerRadius::same(6), Stroke::new(1.8, FERIEN), StrokeKind::Outside);
                    p.rect_filled(cell, CornerRadius::same(5), Color32::from_rgb(200, 202, 214));
                }
                8 => {
                    p.rect_filled(cell, CornerRadius::same(5), Color32::from_rgb(200, 202, 214));
                    p.circle_filled(Pos2::new(cell.left() + 4.5, cell.bottom() - 4.5), 2.3, Color32::WHITE);
                }
                10 => {
                    p.rect_filled(cell, CornerRadius::same(5), colors[0]);
                    let band = Rect::from_center_size(Pos2::new(cell.center().x, cell.top() + 4.0), Vec2::new(cell.width() * 0.55, 5.0));
                    p.rect_filled(band, CornerRadius::same(3), Color32::WHITE);
                    p.rect_filled(band.shrink(1.2), CornerRadius::same(2), colors[1]);
                }
                9 => {
                    p.rect_filled(cell, CornerRadius::same(5), Color32::from_rgb(200, 202, 214));
                    let c = Pos2::new(cell.right() - 5.0, cell.bottom() - 5.0);
                    p.circle_filled(c, 3.8, Color32::WHITE);
                    p.line_segment([c, c + Vec2::new(0.0, -2.4)], Stroke::new(1.1, INK));
                    p.line_segment([c, c + Vec2::new(1.8, 0.0)], Stroke::new(1.1, INK));
                }
                _ => {
                    p.rect_stroke(cell, CornerRadius::same(5), Stroke::new(2.0, RED), StrokeKind::Inside);
                }
            }
            ui.label(RichText::new(t).size(13.0));
        });
    }
}

fn mini_pattern(ui: &mut Ui, pat: &[P], colors: &[Color32; 2]) {
    let weeks = pat.len().div_ceil(7);
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0 * 10.0, weeks as f32 * 10.0), Sense::hover());
    for (i, p) in pat.iter().enumerate() {
        let c = Rect::from_min_size(r.min + Vec2::new((i % 7) as f32 * 10.0, (i / 7) as f32 * 10.0), Vec2::splat(8.5));
        ui.painter().rect_filled(c, CornerRadius::same(2), colors[p.idx()]);
    }
}

fn pdf_preview(ui: &mut Ui, days: &[DayInfo], colors: &[Color32; 2], year: i32) {
    let w = ui.available_width();
    let h = w * 0.62;
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r.translate(Vec2::new(0.0, 4.0)), CornerRadius::same(10), Color32::from_black_alpha(12));
    p.rect_filled(r, CornerRadius::same(10), Color32::from_rgb(247, 248, 252));
    p.rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, LINE), StrokeKind::Inside);
    p.text(r.min + Vec2::new(14.0, 16.0), Align2::LEFT_CENTER, format!("Kinder Kalender {year}"), bold(13.0), INK);
    let gx = r.left() + 12.0;
    let gy = r.top() + 32.0;
    let mw = (r.width() - 24.0 - 18.0) / 4.0;
    let mh = (r.height() - 44.0 - 12.0) / 3.0;
    for m in 0..12usize {
        let x = gx + (m % 4) as f32 * (mw + 6.0);
        let y = gy + (m / 4) as f32 * (mh + 6.0);
        let mr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(mw, mh));
        p.rect_filled(mr, CornerRadius::same(4), Color32::WHITE);
        let cw = (mw - 8.0) / 7.0;
        let ch = (mh - 10.0) / 6.0;
        let off = model::d(year, m as u32 + 1, 1).weekday().num_days_from_monday() as usize;
        for di in days.iter().filter(|d| d.date.month0() as usize == m) {
            let k = off + di.date.day0() as usize;
            let c = Rect::from_min_size(Pos2::new(x + 4.0 + cw * (k % 7) as f32, y + 6.0 + ch * (k / 7) as f32), Vec2::new(cw, ch)).shrink(0.6);
            if di.ferien.is_some() {
                p.rect_stroke(c, CornerRadius::same(1), Stroke::new(1.0, FERIEN), StrokeKind::Outside);
            }
            paint_day(p, c, 1.0, di.handover_from.map(|h| colors[h.idx()]), colors[di.who.idx()]);
        }
    }
}

impl eframe::App for KinderApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_screenshot(&ctx);
        self.poll_dialog();
        let from = model::d(self.year, 1, 1);
        let to = if self.plan.include_next_january { model::d(self.year + 1, 1, 31) } else { model::d(self.year, 12, 31) };
        // `all` enthält ggf. den Januar des Folgejahres, `days` nur das Jahr (für Prozente und Auswertungen)
        let all = self.plan.compute(from, to);
        let days: Vec<DayInfo> = all.iter().filter(|d| d.date.year() == self.year).cloned().collect();
        let st = model::stats(&days);

        egui::Panel::left("nav")
            .exact_size(250.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(CARD).inner_margin(Margin::symmetric(16, 0)).stroke(Stroke::new(1.0, LINE)))
            .show(ui, |ui| {
                self.sidebar(ui, &st);
            });

        egui::CentralPanel::no_frame()
            .frame(Frame::new().fill(BG).inner_margin(Margin { left: 28, right: 28, top: 22, bottom: 22 }))
            .show(ui, |ui| {
                self.header(ui);
                ui.add_space(16.0);
                match self.page {
                    Page::Overview => self.overview(ui, &all, &st),
                    Page::Pattern => {
                        egui::ScrollArea::vertical().id_salt("pat").show(ui, |ui| {
                            ui.columns(2, |cols| {
                                self.pattern_page(&mut cols[0]);
                                self.pattern_page_right(&mut cols[1]);
                            });
                        });
                    }
                    Page::Ferien => {
                        egui::ScrollArea::vertical().id_salt("fer").show(ui, |ui| self.ferien_page(ui, &days));
                    }
                    Page::Termine => {
                        egui::ScrollArea::vertical().id_salt("ter").show(ui, |ui| self.termine_page(ui));
                    }
                    Page::Familie => {
                        egui::ScrollArea::vertical().id_salt("fam").show(ui, |ui| self.familie_page(ui));
                    }
                    Page::Export => {
                        egui::ScrollArea::vertical().id_salt("exp").show(ui, |ui| self.export_page(ui, &days, &all));
                    }
                    Page::Share => {
                        egui::ScrollArea::vertical().id_salt("share").show(ui, |ui| self.share_page(ui));
                    }
                }
            });
        self.autosave(&ctx);
    }

    fn on_exit(&mut self) {
        if self.screenshot.is_none() {
            let s = serde_json::to_string(&self.plan).unwrap_or_default();
            if s != self.last_saved {
                let old = self.last_plan.clone();
                for t in self.plan.changed_sections(&old) {
                    self.plan.add_log(self.local.me, t);
                }
                let _ = model::save_to(&self.plan, &self.current_path());
            }
        }
    }
}
