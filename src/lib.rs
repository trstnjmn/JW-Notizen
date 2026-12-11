//! Deutschsprachiger Nachbau einer theokratischen Notizen-App.
//! Alles lokal, keine Konten, alle Funktionen freigeschaltet, Export/Import als Datei.

use eframe::{egui, App as EframeApp, CreationContext, NativeOptions};
use egui::{
    Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Id, Painter, Pos2, Rect,
    Sense, Shape, Stroke, Ui,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::Hash;

// ---------------------------------------------------------------- Farben
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    secondary: Color32,
    border: Color32,
    fg: Color32,
    muted: Color32,
}
const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x12, 0x12, 0x12),
    panel: Color32::from_rgb(0x17, 0x17, 0x17),
    secondary: Color32::from_rgb(0x1f, 0x1f, 0x1f),
    border: Color32::from_rgb(0x26, 0x26, 0x26),
    fg: Color32::from_rgb(0xf0, 0xf2, 0xf4),
    muted: Color32::from_rgb(0x98, 0xa6, 0xb3),
};
const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xff, 0xff, 0xff),
    panel: Color32::from_rgb(0xf7, 0xf7, 0xf7),
    secondary: Color32::from_rgb(0xec, 0xec, 0xec),
    border: Color32::from_rgb(0xe5, 0xe7, 0xeb),
    fg: Color32::from_rgb(0x22, 0x22, 0x22),
    muted: Color32::from_rgb(0x6b, 0x72, 0x80),
};
const ORANGE: Color32 = Color32::from_rgb(0xff, 0x70, 0x29);
const PROMO_BG: Color32 = Color32::from_rgb(0x1c, 0x2c, 0x5f);
const ORANGE_DARK: Color32 = Color32::from_rgb(0x7a, 0x3a, 0x1a);
const BLUE_GREY: Color32 = Color32::from_rgb(0x6b, 0x84, 0xa0);
const FONT_SIZES: [f32; 7] = [12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0];
const UI_SCALES: [f32; 5] = [0.90, 0.95, 1.0, 1.05, 1.10];

fn font(size: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(size, FontFamily::Name("bold".into()))
    } else {
        FontId::new(size, FontFamily::Proportional)
    }
}
fn setup_fonts(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert(
        "OpenSans".into(),
        FontData::from_static(include_bytes!("../assets/OpenSans-Regular.ttf")),
    );
    f.font_data.insert(
        "OpenSans-Bold".into(),
        FontData::from_static(include_bytes!("../assets/OpenSans-Bold.ttf")),
    );
    f.font_data.insert(
        "OpenSans-Semibold".into(),
        FontData::from_static(include_bytes!("../assets/OpenSans-Semibold.ttf")),
    );
    f.families.insert(
        FontFamily::Proportional,
        vec!["OpenSans".into(), "Ubuntu-Light".into()],
    );
    f.families.insert(
        FontFamily::Name("bold".into()),
        vec!["OpenSans-Bold".into(), "OpenSans".into()],
    );
    f.families.insert(
        FontFamily::Name("semi".into()),
        vec!["OpenSans-Semibold".into(), "OpenSans".into()],
    );
    ctx.set_fonts(f);
}

// ---------------------------------------------------------------- Daten
#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: String,
    title: String,
    content: String,
    category_id: String,
    date: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Category {
    id: String,
    name: String,
    sort_order: usize,
}
#[derive(Serialize, Deserialize, Clone)]
struct Prefs {
    dark: bool,
    font_idx: usize,
    scale_idx: usize,
    premium: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self { dark: true, font_idx: 2, scale_idx: 2, premium: true }
    }
}
#[derive(Serialize, Deserialize, Clone, Default)]
struct Data {
    version: u32,
    notes: Vec<Note>,
    categories: Vec<Category>,
    program_notes: BTreeMap<String, String>,
    prefs: Prefs,
}
fn default_note(id: &str, title: &str, content: &str, cat: &str, date: &str) -> Note {
    Note {
        id: id.into(),
        title: title.into(),
        content: content.into(),
        category_id: cat.into(),
        date: date.into(),
    }
}
fn default_data() -> Data {
    Data {
        version: 1,
        categories: vec![
            Category { id: "cat-study".into(), name: "Persönliches Studium".into(), sort_order: 0 },
            Category { id: "cat-meeting".into(), name: "Zusammenkünfte".into(), sort_order: 1 },
            Category { id: "cat-ministry".into(), name: "Dienst".into(), sort_order: 2 },
            Category { id: "cat-thoughts".into(), name: "Gedanken".into(), sort_order: 3 },
        ],
        notes: vec![
            default_note(
                "note-1",
                "Gedanken über Geduld",
                "# Gedanken über Geduld\n**Geduld** ist eine Eigenschaft, die tägliche Übung erfordert. Einige Anregungen:\n- Zuhören, bevor man antwortet\n- Die Situation des anderen berücksichtigen\n- An die eigenen Grenzen denken\n\nSprüche 16:32",
                "cat-study",
                "12. Mai 2026, 12:00",
            ),
            default_note("note-2", "Wochenlesung", "Kapitel 12-15. Randnotizen: reines Herz, Beständigkeit.", "cat-study", "11. Mai 2026, 12:00"),
            default_note("note-3", "Höhepunkte des Vortrags", "Drei praktische Grundsätze für die Familie.", "cat-meeting", "10. Mai 2026, 12:00"),
            default_note("note-4", "Wiederholungsfragen", "Was ist die Kernbotschaft? Wie kann man sie anwenden?", "cat-meeting", "9. Mai 2026, 12:00"),
            default_note("note-5", "Interessantes Gespräch", "Offen für ein Gespräch. Beim nächsten Mal Gedanken zur Hoffnung mitnehmen.", "cat-ministry", "8. Mai 2026, 12:00"),
            default_note("note-6", "Gebiet im Norden", "Noch offene Straßen bis Monatsende.", "cat-ministry", "7. Mai 2026, 12:00"),
            default_note("note-7", "Tägliche Dankbarkeit", "Drei schöne Dinge von heute.", "cat-thoughts", "6. Mai 2026, 12:00"),
            default_note("note-8", "Ziel des Monats", "Besser zuhören in Gesprächen.", "cat-thoughts", "5. Mai 2026, 12:00"),
        ],
        program_notes: BTreeMap::new(),
        prefs: Prefs::default(),
    }
}
fn data_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    std::path::PathBuf::from(home)
        .join(".local/share/theokratische-notizen/daten.json")
}
fn load_data() -> Data {
    std::fs::read_to_string(data_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Data>(&s).ok())
        .filter(|d| d.version >= 1 && !d.categories.is_empty())
        .unwrap_or_else(default_data)
}
fn save_data(d: &Data) {
    if let Some(dir) = data_path().parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(s) = serde_json::to_string_pretty(d) {
        let _ = std::fs::write(data_path(), s);
    }
}

// ---------------------------------------------------------------- Programme
#[derive(Clone)]
struct Part {
    id: &'static str,
    time: &'static str,
    title: &'static str,
    icon: &'static str, // "video", "music", "talk"
    note_hint: &'static str,
}
fn congress_parts() -> Vec<Vec<Part>> {
    vec![
        vec![
            Part { id: "k-f-1", time: "9:20", title: "Musikvideo", icon: "video", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-f-2", time: "9:30", title: "Lied 160 und Gebet", icon: "music", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-f-3", time: "9:40", title: "VORTRAG DES VORSITZENDEN: Ist ewiges Glück möglich?", icon: "talk", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-f-4", time: "10:10", title: "Symposium: Glück, das bleibt", icon: "talk", note_hint: "Schreibe deine Notizen hier..." },
        ],
        vec![
            Part { id: "k-s-1", time: "9:20", title: "Musikvideo", icon: "video", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-s-2", time: "9:30", title: "Lied und Gebet", icon: "music", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-s-3", time: "9:40", title: "Vortrag: Woran sich Glück erkennen lässt", icon: "talk", note_hint: "Schreibe deine Notizen hier..." },
        ],
        vec![
            Part { id: "k-o-1", time: "9:20", title: "Musikvideo", icon: "video", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-o-2", time: "9:30", title: "Lied und Gebet", icon: "music", note_hint: "Schreibe deine Notizen hier..." },
            Part { id: "k-o-3", time: "9:40", title: "Öffentlicher Vortrag", icon: "talk", note_hint: "Schreibe deine Notizen hier..." },
        ],
    ]
}
fn circuit_parts() -> Vec<Part> {
    vec![
        Part { id: "c-1", time: "9:40", title: "Musik", icon: "music", note_hint: "Schreibe hier deine Notizen..." },
        Part { id: "c-2", time: "9:50", title: "Lied 85 und Gebet", icon: "music", note_hint: "Schreibe hier deine Notizen..." },
        Part { id: "c-3", time: "10:00", title: "„Nach solchen Anbetern sucht der Vater“", icon: "talk", note_hint: "Schreibe hier deine Notizen..." },
        Part { id: "c-4", time: "10:40", title: "Wiederholungsfragen", icon: "talk", note_hint: "Schreibe hier deine Notizen..." },
    ]
}

// ---------------------------------------------------------------- Zustand
#[derive(PartialEq, Clone, Copy)]
enum Screen { Notes, Editor, Congress, Circuit, Settings, Info }
#[derive(PartialEq, Clone, Copy)]
enum FMode { Export, Import }

struct JwApp {
    data: Data,
    screen: Screen,
    sidebar: bool,
    search_open: bool,
    search: String,
    selected_cat: Option<String>,
    active_note: String,
    editor_edit: bool,
    editor_title: String,
    editor_content: String,
    day: usize,
    circuit_tab: usize,
    session_open: bool,
    active_part: Option<String>,
    menu_note: Option<String>,
    dialog: Option<FMode>,
    dialog_path: String,
    info_kind: String,
    status: String,
    scroll: f32,
    layout_scale: f32,
    screenshot_path: Option<String>,
    frames: u32,
    shot_done: bool,
}
impl JwApp {
    fn new(cc: &CreationContext<'_>, screenshot: Option<String>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let data = load_data();
        let title = data.notes.first().map(|n| n.title.clone()).unwrap_or_default();
        let content = data.notes.first().map(|n| n.content.clone()).unwrap_or_default();
        Self {
            active_note: data.notes.first().map(|n| n.id.clone()).unwrap_or_default(),
            editor_title: title,
            editor_content: content,
            data,
            screen: Screen::Notes,
            sidebar: screenshot.is_some(),
            search_open: false,
            search: String::new(),
            selected_cat: if screenshot.is_some() { Some("cat-study".into()) } else { None },
            editor_edit: false,
            day: 0,
            circuit_tab: 0,
            session_open: true,
            active_part: None,
            menu_note: None,
            dialog: None,
            dialog_path: default_export_path(),
            info_kind: "Aktuell".into(),
            status: String::new(),
            scroll: 0.0,
            layout_scale: 1.0,
            screenshot_path: screenshot,
            frames: 0,
            shot_done: false,
        }
    }
    fn s(&self) -> f32 { self.layout_scale }
    fn pal(&self) -> Palette { if self.data.prefs.dark { DARK } else { LIGHT } }
    fn prefs_scale(&self) -> f32 { UI_SCALES[self.data.prefs.scale_idx.min(4)] }
    fn note_font(&self) -> f32 { FONT_SIZES[self.data.prefs.font_idx.min(6)] }
    fn persist(&self) { save_data(&self.data); }
    fn note_mut(&mut self, id: &str) -> Option<&mut Note> {
        self.data.notes.iter_mut().find(|n| n.id == id)
    }
    fn cat_name(&self, id: &str) -> String {
        self.data.categories.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_else(|| "Ohne Bereich".into())
    }
    fn open_editor(&mut self, id: &str) {
        if let Some(n) = self.data.notes.iter().find(|n| n.id == id).cloned() {
            self.active_note = n.id;
            self.editor_title = n.title;
            self.editor_content = n.content;
            self.editor_edit = false;
            self.screen = Screen::Editor;
            self.scroll = 0.0;
        }
    }
    fn save_editor(&mut self) {
        let title = if self.editor_title.trim().is_empty() { "Unbenannte Notiz".into() } else { self.editor_title.clone() };
        let content = self.editor_content.clone();
        let id = self.active_note.clone();
        if let Some(n) = self.note_mut(&id) {
            n.title = title;
            n.content = content;
        }
        self.persist();
    }
    fn new_note(&mut self) {
        let id = format!("note-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
        let cat = self.selected_cat.clone().unwrap_or_else(|| self.data.categories.first().map(|c| c.id.clone()).unwrap_or_default());
        let date = today_string();
        self.data.notes.insert(0, default_note(&id, "", "", &cat, &date));
        self.persist();
        self.open_editor(&id);
        self.editor_edit = true;
    }
    fn filtered_notes(&self) -> Vec<Note> {
        let q = self.search.to_lowercase();
        self.data.notes.iter().filter(|n| {
            let cat_ok = self.selected_cat.as_ref().map(|c| *c == n.category_id).unwrap_or(true);
            let q_ok = q.is_empty() || n.title.to_lowercase().contains(&q) || n.content.to_lowercase().contains(&q);
            cat_ok && q_ok
        }).cloned().collect()
    }
}
fn default_export_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    format!("{home}/jw-notizen-export.json")
}
fn today_string() -> String {
    // kurze, locale-unabhängige Angabe
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let (y, m, d) = civil_from_days(days);
    format!("{d:02}. {} {y}, 12:00", german_month(m))
}
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m, d)
}
fn german_month(m: i64) -> &'static str {
    match m {
        1 => "Januar", 2 => "Februar", 3 => "März", 4 => "April", 5 => "Mai", 6 => "Juni",
        7 => "Juli", 8 => "August", 9 => "September", 10 => "Oktober", 11 => "November", _ => "Dezember",
    }
}

// ---------------------------------------------------------------- Icons
fn line(p: &Painter, a: Pos2, b: Pos2, color: Color32, w: f32) {
    p.line_segment([a, b], Stroke::new(w, color));
}
fn icon_menu(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x;
    let y = r.center().y;
    for dy in [-0.22, 0.0, 0.22] {
        line(&p, egui::pos2(x - w * 0.25, y + w * dy), egui::pos2(x + w * 0.25, y + w * dy), c, 1.8);
    }
}
fn icon_search(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let center = egui::pos2(r.center().x - w * 0.07, r.center().y - w * 0.07);
    p.circle_stroke(center, w * 0.27, Stroke::new(1.9_f32, c));
    line(&p, egui::pos2(center.x + w * 0.20, center.y + w * 0.20), egui::pos2(r.center().x + w * 0.30, r.center().y + w * 0.30), c, 1.9);
}
fn icon_plus(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y;
    line(&p, egui::pos2(x - w * 0.26, y), egui::pos2(x + w * 0.26, y), c, 2.0);
    line(&p, egui::pos2(x, y - w * 0.26), egui::pos2(x, y + w * 0.26), c, 2.0);
}
fn icon_folder(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y;
    let a = w * 0.30;
    p.rect_stroke(Rect::from_center_size(egui::pos2(x, y + a * 0.16), egui::vec2(a * 2.0, a * 1.55)), 1.0, Stroke::new(1.6_f32, c));
    line(&p, egui::pos2(x - a, y - a * 0.20), egui::pos2(x - a * 0.55, y - a * 0.20), c, 1.6);
    line(&p, egui::pos2(x - a, y - a * 0.20), egui::pos2(x - a, y - a * 0.62), c, 1.6);
    line(&p, egui::pos2(x - a, y - a * 0.62), egui::pos2(x - a * 0.05, y - a * 0.62), c, 1.6);
}
fn icon_doc(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y;
    let a = w * 0.26;
    p.add(Shape::convex_polygon(
        vec![egui::pos2(x - a, y - a * 1.3), egui::pos2(x + a * 0.6, y - a * 1.3), egui::pos2(x + a, y - a * 0.9), egui::pos2(x + a, y + a * 1.3), egui::pos2(x - a, y + a * 1.3)],
        Color32::TRANSPARENT,
        Stroke::new(1.6_f32, c),
    ));
    line(&p, egui::pos2(x + a * 0.6, y - a * 1.3), egui::pos2(x + a * 0.6, y - a * 0.9), c, 1.5);
    line(&p, egui::pos2(x + a * 0.6, y - a * 0.9), egui::pos2(x + a, y - a * 0.9), c, 1.5);
}
fn icon_calendar(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y; let a = w * 0.28;
    p.rect_stroke(Rect::from_center_size(egui::pos2(x, y + a * 0.1), egui::vec2(a * 2.0, a * 1.8)), 1.0, Stroke::new(1.6_f32, c));
    line(&p, egui::pos2(x - a, y - a * 0.28), egui::pos2(x + a, y - a * 0.28), c, 1.6);
    for dx in [-0.5, 0.0, 0.5] { for dy in [0.15, 0.55] {
        p.circle_filled(egui::pos2(x + a * dx * 1.4, y + a * dy * 1.8), 1.2, c);
    }}
}
fn icon_help(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y; let a = w * 0.30;
    p.circle_stroke(egui::pos2(x, y), a, Stroke::new(1.6_f32, c));
    p.circle_filled(egui::pos2(x, y), a * 0.20, c);
    for i in 0..8 {
        let an = (i as f32) * std::f32::consts::TAU / 8.0;
        let (sn, cs) = an.sin_cos();
        line(&p, egui::pos2(x + cs * a, y + sn * a), egui::pos2(x + cs * a * 1.35, y + sn * a * 1.35), c, 1.6);
    }
}
fn icon_video(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y; let a = w * 0.28;
    p.rect_stroke(Rect::from_center_size(egui::pos2(x - a * 0.25, y), egui::vec2(a * 1.5, a * 1.2)), 1.0, Stroke::new(1.6_f32, c));
    p.add(Shape::convex_polygon(
        vec![egui::pos2(x + a * 0.6, y - a * 0.55), egui::pos2(x + a * 1.25, y - a * 0.85), egui::pos2(x + a * 1.25, y + a * 0.85), egui::pos2(x + a * 0.6, y + a * 0.55)],
        Color32::TRANSPARENT, Stroke::new(1.6_f32, c),
    ));
}
fn icon_music(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height());
    let x = r.center().x; let y = r.center().y; let a = w * 0.28;
    p.circle_filled(egui::pos2(x - a * 0.5, y + a * 0.6), a * 0.38, c);
    line(&p, egui::pos2(x - a * 0.16, y + a * 0.6), egui::pos2(x - a * 0.16, y - a * 0.9), c, 1.8);
    line(&p, egui::pos2(x - a * 0.16, y - a * 0.9), egui::pos2(x + a * 0.7, y - a * 0.65), c, 1.8);
    line(&p, egui::pos2(x + a * 0.7, y - a * 0.65), egui::pos2(x + a * 0.7, y + a * 0.1), c, 1.8);
    p.circle_filled(egui::pos2(x + a * 0.45, y + a * 0.12), a * 0.32, c);
}
fn icon_dots(p: &Painter, r: Rect, c: Color32) {
    let x = r.center().x; let y = r.center().y;
    for dy in [-0.24, 0.0, 0.24] { p.circle_filled(egui::pos2(x, y + r.height() * dy), 1.7, c); }
}
fn icon_chevron(p: &Painter, r: Rect, c: Color32, down: bool, left: bool) {
    let w = r.width().min(r.height()); let x = r.center().x; let y = r.center().y; let a = w * 0.18;
    if left {
        line(&p, egui::pos2(x + a * 0.6, y - a), egui::pos2(x - a * 0.6, y), c, 1.7);
        line(&p, egui::pos2(x - a * 0.6, y), egui::pos2(x + a * 0.6, y + a), c, 1.7);
    } else if down {
        line(&p, egui::pos2(x - a, y - a * 0.5), egui::pos2(x, y + a * 0.5), c, 1.7);
        line(&p, egui::pos2(x, y + a * 0.5), egui::pos2(x + a, y - a * 0.5), c, 1.7);
    } else {
        line(&p, egui::pos2(x - a, y + a * 0.5), egui::pos2(x, y - a * 0.5), c, 1.7);
        line(&p, egui::pos2(x, y - a * 0.5), egui::pos2(x + a, y + a * 0.5), c, 1.7);
    }
}
fn icon_gear(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height()); let x = r.center().x; let y = r.center().y; let a = w * 0.26;
    p.circle_stroke(egui::pos2(x, y), a * 0.62, Stroke::new(1.6_f32, c));
    for i in 0..8 {
        let an = (i as f32) * std::f32::consts::TAU / 8.0;
        let (sn, cs) = an.sin_cos();
        line(&p, egui::pos2(x + cs * a * 0.75, y + sn * a * 0.75), egui::pos2(x + cs * a * 1.12, y + sn * a * 1.12), c, 1.9);
    }
}
fn icon_undo(p: &Painter, r: Rect, c: Color32, redo: bool) {
    let w = r.width().min(r.height()); let x = r.center().x; let y = r.center().y; let a = w * 0.22;
    let (bx, dir) = if redo { (x + a, -1.0) } else { (x - a, 1.0) };
    line(&p, egui::pos2(x - a * dir, y + a * 0.55), egui::pos2(x + a * 0.9 * dir, y + a * 0.55), c, 1.7);
    line(&p, egui::pos2(x - a * dir, y + a * 0.55), egui::pos2(x - a * dir, y - a * 0.25), c, 1.7);
    line(&p, egui::pos2(x - a * dir, y - a * 0.25), egui::pos2(bx, y + a * 0.55), c, 1.7);
    let _ = bx;
}
fn icon_sort(p: &Painter, r: Rect, c: Color32) {
    let w = r.width().min(r.height()); let x = r.center().x; let y = r.center().y; let a = w * 0.26;
    line(&p, egui::pos2(x - a * 0.5, y - a), egui::pos2(x - a * 0.5, y + a), c, 1.6);
    line(&p, egui::pos2(x - a * 0.85, y - a * 0.6), egui::pos2(x - a * 0.5, y - a), c, 1.6);
    line(&p, egui::pos2(x - a * 0.15, y - a * 0.6), egui::pos2(x - a * 0.5, y - a), c, 1.6);
    line(&p, egui::pos2(x + a * 0.5, y - a), egui::pos2(x + a * 0.5, y + a), c, 1.6);
    line(&p, egui::pos2(x + a * 0.15, y + a * 0.6), egui::pos2(x + a * 0.5, y + a), c, 1.6);
    line(&p, egui::pos2(x + a * 0.85, y + a * 0.6), egui::pos2(x + a * 0.5, y + a), c, 1.6);
}
fn logo(p: &Painter, cx: f32, cy: f32, s: f32, pal: Palette) {
    let a = 20.0 * s;
    line(&p, egui::pos2(cx - 5.0 * s, cy - 17.0 * s), egui::pos2(cx + 5.0 * s, cy - 17.0 * s), pal.muted, 1.2 * s);
    line(&p, egui::pos2(cx - 9.0 * s, cy - 21.0 * s), egui::pos2(cx + 9.0 * s, cy - 21.0 * s), pal.muted, 1.2 * s);
    p.add(Shape::convex_polygon(
        vec![egui::pos2(cx, cy - 3.0 * s), egui::pos2(cx - a, cy - 11.0 * s), egui::pos2(cx - a * 0.82, cy + 1.0 * s), egui::pos2(cx, cy + 7.0 * s)],
        ORANGE, Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![egui::pos2(cx, cy - 3.0 * s), egui::pos2(cx + a, cy - 11.0 * s), egui::pos2(cx + a * 0.82, cy + 1.0 * s), egui::pos2(cx, cy + 7.0 * s)],
        ORANGE, Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![egui::pos2(cx - a * 0.82, cy + 3.0 * s), egui::pos2(cx, cy + 9.0 * s), egui::pos2(cx, cy + 15.0 * s), egui::pos2(cx - a * 0.72, cy + 10.0 * s)],
        pal.muted, Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![egui::pos2(cx + a * 0.82, cy + 3.0 * s), egui::pos2(cx, cy + 9.0 * s), egui::pos2(cx, cy + 15.0 * s), egui::pos2(cx + a * 0.72, cy + 10.0 * s)],
        pal.muted, Stroke::NONE,
    ));
    p.text(egui::pos2(cx, cy + 17.0 * s), Align2::CENTER_TOP, "Notizen", font(10.0 * s, true), pal.muted);
}

// ---------------------------------------------------------------- UI-Helfer
fn text(p: &Painter, pos: Pos2, s: &str, size: f32, color: Color32, bold: bool) {
    p.text(pos, Align2::LEFT_TOP, s, font(size, bold), color);
}
fn center_text(p: &Painter, pos: Pos2, s: &str, size: f32, color: Color32, bold: bool) {
    p.text(pos, Align2::CENTER_CENTER, s, font(size, bold), color);
}
fn hit(ui: &Ui, clip: Rect, r: Rect, id: impl Hash) -> egui::Response {
    ui.interact(r.intersect(clip), ui.auto_id_with(id), Sense::click())
}
fn hline(p: &Painter, x1: f32, x2: f32, y: f32, w: f32, c: Color32) {
    p.line_segment([egui::pos2(x1, y), egui::pos2(x2, y)], Stroke::new(w, c));
}
fn vline(p: &Painter, x: f32, y1: f32, y2: f32, w: f32, c: Color32) {
    p.line_segment([egui::pos2(x, y1), egui::pos2(x, y2)], Stroke::new(w, c));
}
fn rounded(p: &Painter, r: Rect, rad: f32, fill: Color32, stroke: Option<Color32>) {
    p.rect_filled(r, rad, fill);
    if let Some(c) = stroke { p.rect_stroke(r, rad, Stroke::new(1.2_f32, c)); }
}
fn short(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max { out.push('…'); }
    out
}
fn wrap_lines(p: &Painter, x: f32, y: f32, width: f32, s: &str, size: f32, c: Color32, bold: bool) -> f32 {
    let font = font(size, bold);
    let mut line_s = String::new();
    let mut yy = y;
    for word in s.split_whitespace() {
        let trial = if line_s.is_empty() { word.to_string() } else { format!("{line_s} {word}") };
        if p.layout_no_wrap(trial.clone(), font.clone(), c).size().x > width && !line_s.is_empty() {
            p.text(egui::pos2(x, yy), Align2::LEFT_TOP, line_s.clone(), font.clone(), c);
            yy += size * 1.45;
            line_s = word.to_string();
        } else { line_s = trial; }
    }
    if !line_s.is_empty() {
        p.text(egui::pos2(x, yy), Align2::LEFT_TOP, line_s, font, c);
        yy += size * 1.45;
    }
    yy - y
}

// ---------------------------------------------------------------- App-UI
impl EframeApp for JwApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(path) = self.screenshot_path.clone() {
            self.frames += 1;
            if self.frames >= 120 && !self.shot_done {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            ctx.request_repaint(); // auch ohne Fokus weiterzeichnen
            if !self.shot_done {
                let events = ctx.input(|i| i.events.clone());
                for ev in events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b(), c.a()]).collect();
                        let _ = image::save_buffer(&path, &rgba, image.size[0] as u32, image.size[1] as u32, image::ColorType::Rgba8);
                        self.shot_done = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(self.pal().bg))
            .show(ctx, |ui| self.ui(ui));
    }
}

impl JwApp {
    fn ui(&mut self, ui: &mut Ui) {
        let outer = ui.max_rect();
        let pal = self.pal();
        // Die App sitzt in einem schmalen, orange umrandeten Fenster auf einem
        // ruhigen Farbhintergrund – so wie die Bilder der ursprünglichen App.
        let k = outer.width() / 810.0;
        let frame = Rect::from_min_max(
            egui::pos2(outer.left() + 65.0 * k, outer.top() + 320.0 * k),
            egui::pos2(outer.right() - 66.0 * k, outer.bottom() + 40.0 * k),
        );
        let p = ui.painter().clone();
        p.rect_filled(outer, 0.0, PROMO_BG);
        // Schriftzug wie auf dem Werbebild: grosse weisse Ueberschrift mit
        // leichtem Schatten und eine etwas hellere, nicht ganz so fette Zeile.
        p.text(egui::pos2(outer.center().x + 3.0 * k, outer.top() + 53.0 * k), Align2::CENTER_TOP, "Abschnitte", font(76.0 * k, true), Color32::from_rgb(0, 0, 84));
        p.text(egui::pos2(outer.center().x, outer.top() + 50.0 * k), Align2::CENTER_TOP, "Abschnitte", font(76.0 * k, true), Color32::WHITE);
        p.text(egui::pos2(outer.center().x, outer.top() + 174.0 * k), Align2::CENTER_TOP, "Ordne sie nach deinem Wunsch", FontId::new(40.0 * k, FontFamily::Name("semi".into())), Color32::from_rgb(0xe9, 0xea, 0xef));
        p.rect_filled(frame, 32.0 * k, pal.bg);
        p.rect_stroke(frame, 32.0 * k, Stroke::new(4.0 * k, ORANGE));
        let full = Rect::from_min_max(frame.min, egui::pos2(frame.max.x, outer.max.y));
        self.layout_scale = self.prefs_scale() * (full.width() / 480.0).clamp(0.75, 1.6);
        ui.visuals_mut().override_text_color = Some(pal.fg);
        ui.visuals_mut().extreme_bg_color = pal.bg;
        ui.visuals_mut().widgets.noninteractive.bg_fill = pal.bg;
        ui.visuals_mut().widgets.inactive.bg_fill = pal.bg;
        ui.visuals_mut().widgets.hovered.bg_fill = pal.secondary;
        ui.visuals_mut().widgets.active.bg_fill = pal.secondary;
        ui.visuals_mut().selection.bg_fill = Color32::from_rgba_unmultiplied(255, 112, 41, 90);
        ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::NONE;
        ui.painter().rect_filled(full, 0.0, pal.bg);
        let _ = ui.allocate_exact_size(full.size(), Sense::hover());

        let s = self.s();
        let header_h = 64.0 * s;
        self.draw_header(ui, full, header_h);
        let content = Rect::from_min_max(egui::pos2(full.left(), full.top() + header_h), full.max);
        hline(ui.painter(), full.left(), full.right(), full.top() + header_h, 1.0, pal.border);

        // Scrollrad
        let delta = ui.input(|i| i.smooth_scroll_delta.y);
        if content.contains(ui.input(|i| i.pointer.hover_pos().unwrap_or(egui::pos2(-1.0, -1.0)))) {
            self.scroll = (self.scroll - delta).max(0.0);
        }
        match self.screen {
            Screen::Notes => self.notes_screen(ui, full, content),
            Screen::Editor => self.editor_screen(ui, full, content),
            Screen::Congress => self.congress_screen(ui, full, content),
            Screen::Circuit => self.circuit_screen(ui, full, content),
            Screen::Settings => self.settings_screen(ui, full, content),
            Screen::Info => self.info_screen(ui, full, content),
        }
        if self.sidebar { self.sidebar(ui, full); }
        if let Some(mode) = self.dialog { self.file_dialog(ui, full, mode); }
        if !self.status.is_empty() {
            let w = 300.0 * s;
            let r = Rect::from_center_size(egui::pos2(full.center().x, full.bottom() - 34.0 * s), egui::vec2(w, 36.0 * s));
            rounded(ui.painter(), r, 18.0 * s, pal.secondary, Some(pal.border));
            center_text(ui.painter(), r.center(), &short(&self.status, 40), 12.0 * s, pal.fg, false);
            if hit(ui, full, r, "toast").clicked() { self.status.clear(); }
        }
    }

    fn draw_header(&mut self, ui: &mut Ui, full: Rect, h: f32) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let cy = full.top() + h * 0.5;
        let menu = Rect::from_center_size(egui::pos2(full.left() + 36.0 * s, cy), egui::vec2(40.0 * s, 40.0 * s));
        p.circle_stroke(menu.center(), 19.0 * s, Stroke::new(1.4_f32, pal.border));
        icon_menu(&p, menu, pal.fg);
        logo(&p, full.center().x, cy - 2.0 * s, s, pal);
        let av = Rect::from_center_size(egui::pos2(full.right() - 36.0 * s, cy), egui::vec2(40.0 * s, 40.0 * s));
        p.circle_filled(av.center(), 19.0 * s, pal.bg);
        p.circle_stroke(av.center(), 19.0 * s, Stroke::new(1.4_f32, ORANGE_DARK));
        center_text(&p, av.center(), "D", 12.0 * s, BLUE_GREY, true);
        if hit(ui, full, menu, "menu").clicked() { self.sidebar = !self.sidebar; self.menu_note = None; }
        if hit(ui, full, av, "avatar").clicked() { self.screen = Screen::Settings; self.sidebar = false; }
        if hit(ui, full, Rect::from_center_size(egui::pos2(full.center().x, cy), egui::vec2(100.0 * s, 50.0 * s)), "logo").clicked() {
            self.screen = Screen::Notes; self.sidebar = false; self.scroll = 0.0;
        }
    }

    fn notes_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let bar_h = 60.0 * s;
        let bar = Rect::from_min_size(content.min, egui::vec2(full.width(), bar_h));
        let sr = Rect::from_center_size(egui::pos2(full.left() + 32.0 * s, bar.center().y), egui::vec2(30.0 * s, 30.0 * s));
        icon_search(&p, sr, pal.muted);
        if hit(ui, content, sr, "search_icon").clicked() { self.search_open = !self.search_open; }
        let mut field = Rect::from_min_size(egui::pos2(full.left() + 55.0 * s, bar.top() + 12.0 * s), egui::vec2(190.0 * s, 34.0 * s));
        if self.search_open {
            ui.put(field, egui::TextEdit::singleline(&mut self.search).font(font(13.0 * s, false)).frame(false).hint_text("Notizen suchen"));
        } else {
            text(&p, egui::pos2(field.left(), field.top() + 8.0 * s), "Notizen", 15.0 * s, pal.muted, false);
        }
        let btn = Rect::from_min_size(egui::pos2(full.right() - 126.0 * s, bar.top() + 10.0 * s), egui::vec2(110.0 * s, 40.0 * s));
        rounded(&p, btn, 20.0 * s, ORANGE, None);
        center_text(&p, btn.center(), "+  Notiz", 13.0 * s, Color32::WHITE, true);
        hline(&p, full.left(), full.right(), bar.bottom(), 1.0, pal.border);
        if hit(ui, content, btn, "new_note").clicked() { self.new_note(); return; }
        if hit(ui, content, field, "search_field").clicked() { self.search_open = true; }

        let list = Rect::from_min_max(egui::pos2(full.left(), bar.bottom()), full.max);
        let clip = ui.painter().with_clip_rect(list);
        let notes = self.filtered_notes();
        let row_h = 148.0 * s;
        let max_scroll = (notes.len() as f32 * row_h - list.height()).max(0.0);
        self.scroll = self.scroll.min(max_scroll);
        let x = full.left() + 22.0 * s;
        for (i, n) in notes.iter().enumerate() {
            let top = list.top() + i as f32 * row_h - self.scroll;
            let row = Rect::from_min_size(egui::pos2(full.left(), top), egui::vec2(full.width(), row_h));
            if !row.intersects(list) { continue; }
            hline(&clip, full.left() + 20.0 * s, full.right() - 20.0 * s, row.bottom(), 1.0, pal.border);
            clip.text(egui::pos2(x, top + 16.0 * s), Align2::LEFT_TOP, &short(&n.title, 34), font(16.0 * s, true), pal.fg);
            let preview = n.content.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join(" ").replace('*', "");
            let ph = wrap_lines(&clip, x, top + 46.0 * s, full.width() - 70.0 * s, &short(&preview, 90), 13.0 * s, pal.muted, false);
            let cat_y = (top + 46.0 * s + ph).max(top + 82.0 * s);
            clip.text(egui::pos2(x, cat_y), Align2::LEFT_TOP, self.cat_name(&n.category_id), font(12.0 * s, true), ORANGE);
            clip.text(egui::pos2(x, cat_y + 22.0 * s), Align2::LEFT_TOP, &n.date, font(12.0 * s, false), pal.muted);
            let dots = Rect::from_center_size(egui::pos2(full.right() - 26.0 * s, top + 24.0 * s), egui::vec2(26.0 * s, 30.0 * s));
            icon_dots(&clip, dots, pal.muted);
            if hit(ui, list, dots, ("dots", i)).clicked() {
                self.menu_note = if self.menu_note.as_deref() == Some(n.id.as_str()) { None } else { Some(n.id.clone()) };
            }
            if hit(ui, list, Rect::from_min_size(row.min, egui::vec2(full.width() - 45.0 * s, row_h)), ("note", i)).clicked() {
                self.open_editor(&n.id); return;
            }
        }
        // kleines Kontextmenü
        if let Some(id) = self.menu_note.clone() {
            if let Some(pos) = notes.iter().position(|n| n.id == id) {
                let top = list.top() + pos as f32 * row_h - self.scroll + 34.0 * s;
                let r = Rect::from_min_size(egui::pos2(full.right() - 160.0 * s, top), egui::vec2(140.0 * s, 96.0 * s));
                let p2 = ui.painter().clone().with_layer_id(egui::LayerId::new(egui::Order::Foreground, Id::new("menu")));
                rounded(&p2, r, 10.0 * s, pal.secondary, Some(pal.border));
                for (i, label) in ["Bearbeiten", "Duplizieren", "Löschen"].iter().enumerate() {
                    let ir = Rect::from_min_size(egui::pos2(r.left(), r.top() + i as f32 * 32.0 * s), egui::vec2(r.width(), 32.0 * s));
                    text(&p2, egui::pos2(r.left() + 14.0 * s, ir.top() + 8.0 * s), label, 12.0 * s, pal.fg, false);
                    if hit(ui, full, ir, ("menu-item", i)).clicked() {
                        self.menu_note = None;
                        match i {
                            0 => self.open_editor(&id),
                            1 => {
                                if let Some(n) = self.data.notes.iter().find(|n| n.id == id).cloned() {
                                    let mut c = n.clone();
                                    c.id = format!("{}-kopie", id);
                                    c.title = format!("{} (Kopie)", n.title);
                                    self.data.notes.insert(0, c);
                                    self.persist();
                                }
                            }
                            _ => { self.data.notes.retain(|n| n.id != id); self.persist(); }
                        }
                        return;
                    }
                }
            }
        }
    }

    fn editor_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let bar_h = 48.0 * s;
        let bar = Rect::from_min_size(content.min, egui::vec2(full.width(), bar_h));
        let back = Rect::from_center_size(egui::pos2(full.left() + 30.0 * s, bar.center().y), egui::vec2(34.0 * s, 34.0 * s));
        icon_chevron(&p, back, pal.fg, false, true);
        let title = if self.editor_title.is_empty() { "Unbenannte Notiz" } else { &self.editor_title };
        center_text(&p, egui::pos2(full.center().x, bar.center().y), &short(title, 24), 15.0 * s, pal.fg, true);
        let gear = Rect::from_center_size(egui::pos2(full.right() - 30.0 * s, bar.center().y), egui::vec2(32.0 * s, 32.0 * s));
        icon_gear(&p, gear, pal.fg);
        hline(&p, full.left(), full.right(), bar.bottom(), 1.0, pal.border);
        if hit(ui, content, back, "back").clicked() { self.save_editor(); self.screen = Screen::Notes; self.scroll = 0.0; return; }
        if hit(ui, content, gear, "gear").clicked() { self.screen = Screen::Settings; return; }

        let tb_h = 46.0 * s;
        let tb = Rect::from_min_size(egui::pos2(full.left(), bar.bottom()), egui::vec2(full.width(), tb_h));
        p.rect_filled(tb, 0.0, pal.panel);
        hline(&p, full.left(), full.right(), tb.bottom(), 1.0, pal.border);
        let mut x = full.left() + 14.0 * s;
        let item = 32.0 * s;
        let u = Rect::from_min_size(egui::pos2(x, tb.top() + 7.0 * s), egui::vec2(item, item));
        icon_undo(&p, u, pal.fg, false); x += item + 4.0 * s;
        let r = Rect::from_min_size(egui::pos2(x, tb.top() + 7.0 * s), egui::vec2(item, item));
        icon_undo(&p, r, pal.muted, true); x += item + 8.0 * s;
        vline(&p, tb.top() + 8.0 * s, tb.top() + 8.0 * s, tb.bottom() - 8.0 * s, 1.0, pal.border); x += 8.0 * s;
        for (lab, glyph) in [("B", "B"), ("I", "I"), ("U", "U")].iter() {
            let ir = Rect::from_min_size(egui::pos2(x, tb.top() + 7.0 * s), egui::vec2(item, item));
            center_text(&p, ir.center(), glyph, 15.0 * s, pal.fg, *lab == "B");
            if hit(ui, content, ir, ("fmt", *lab)).clicked() {
                let mark = match *lab { "B" => "**", "I" => "*", _ => "__" };
                self.editor_content.push_str(&format!(" {mark}Text{mark}"));
                self.save_editor();
            }
            x += item + 6.0 * s;
        }
        vline(&p, x, tb.top() + 8.0 * s, tb.bottom() - 8.0 * s, 1.0, pal.border); x += 10.0 * s;
        center_text(&p, egui::pos2(x + 8.0 * s, tb.center().y), "¶", 16.0 * s, pal.fg, false);
        x += 26.0 * s;
        icon_chevron(&p, Rect::from_center_size(egui::pos2(x, tb.center().y), egui::vec2(20.0 * s, 20.0 * s)), pal.muted, true, false);
        x += 26.0 * s;
        vline(&p, x, tb.top() + 8.0 * s, tb.bottom() - 8.0 * s, 1.0, pal.border); x += 14.0 * s;
        let list_r = Rect::from_min_size(egui::pos2(x, tb.top() + 7.0 * s), egui::vec2(item, item));
        for dy in [-0.22, 0.0, 0.22] {
            let yy = list_r.center().y + item * dy;
            p.circle_filled(egui::pos2(list_r.left() + 5.0 * s, yy), 1.5 * s, pal.fg);
            line(&p, egui::pos2(list_r.left() + 12.0 * s, yy), egui::pos2(list_r.right() - 3.0 * s, yy), pal.fg, 1.5 * s);
        }
        if hit(ui, content, list_r, "list").clicked() {
            self.editor_content.push_str("\n- Neuer Punkt");
            self.save_editor();
        }
        let edit_btn = Rect::from_min_size(egui::pos2(full.right() - 96.0 * s, tb.top() + 9.0 * s), egui::vec2(82.0 * s, 28.0 * s));
        rounded(&p, edit_btn, 14.0 * s, pal.secondary, Some(pal.border));
        center_text(&p, edit_btn.center(), if self.editor_edit { "Fertig" } else { "Bearbeiten" }, 11.0 * s, pal.fg, true);
        if hit(ui, content, edit_btn, "edit_toggle").clicked() { self.editor_edit = !self.editor_edit; if !self.editor_edit { self.save_editor(); } }

        let body = Rect::from_min_max(egui::pos2(full.left(), tb.bottom()), full.max);
        if self.editor_edit {
            let r = Rect::from_min_size(egui::pos2(body.left() + 20.0 * s, body.top() + 10.0 * s), egui::vec2(body.width() - 40.0 * s, body.height() - 20.0 * s));
            let fsize = self.note_font() * s;
            ui.put(r, egui::TextEdit::multiline(&mut self.editor_content).font(font(fsize, false)).frame(false).desired_width(f32::INFINITY));
            if self.editor_content != self.data.notes.iter().find(|n| n.id == self.active_note).map(|n| n.content.clone()).unwrap_or_default() {
                self.save_editor();
            }
        } else {
            let clip = ui.painter().with_clip_rect(body);
            self.render_content(&clip, body, s, pal);
        }
    }

    fn render_content(&self, p: &Painter, body: Rect, s: f32, pal: Palette) {
        let x = body.left() + 22.0 * s;
        let mut y = body.top() + 22.0 * s;
        let w = body.width() - 46.0 * s;
        let body_size = self.note_font() * s * 1.05;
        for raw in self.editor_content.lines() {
            let l = raw.trim();
            if l.is_empty() { y += 12.0 * s; continue; }
            if let Some(h) = l.strip_prefix("# ") {
                y += wrap_lines(&p, x, y, w, h, body_size * 1.25, pal.fg, true) + 6.0 * s;
            } else if let Some(b) = l.strip_prefix("- ") {
                p.circle_filled(egui::pos2(x + 5.0 * s, y + body_size * 0.6), 2.6 * s, pal.fg);
                y += wrap_lines(&p, x + 20.0 * s, y, w - 20.0 * s, &strip_marks(b), body_size, pal.fg, false) + 6.0 * s;
            } else if is_verse_ref(l) {
                p.text(egui::pos2(x + 12.0 * s, y), Align2::LEFT_TOP, l, font(body_size, true), ORANGE);
                let tw = p.layout_no_wrap(l.to_string(), font(body_size, true), ORANGE).size().x;
                p.line_segment([egui::pos2(x + 12.0 * s, y + body_size * 1.2), egui::pos2(x + 12.0 * s + tw, y + body_size * 1.2)], Stroke::new(1.0 * s, ORANGE));
                p.rect_filled(Rect::from_min_size(egui::pos2(x + 2.0 * s, y - 6.0 * s), egui::vec2(3.0 * s, body_size * 1.5)), 1.0 * s, ORANGE);
                y += body_size * 1.6;
                let card = Rect::from_min_size(egui::pos2(x + 12.0 * s, y), egui::vec2(w - 20.0 * s, 76.0 * s));
                rounded(&p, card, 10.0 * s, pal.panel, Some(pal.border));
                p.text(egui::pos2(card.left() + 14.0 * s, card.top() + 12.0 * s), Align2::LEFT_TOP, l, font(12.0 * s, true), ORANGE);
                wrap_lines(&p, card.left() + 14.0 * s, card.top() + 36.0 * s, card.width() - 28.0 * s, "Eigene Gedanken zum Bibelvers ergänzen …", 12.0 * s, pal.fg, false);
                y += 92.0 * s;
            } else {
                let bold = l.starts_with("**");
                y += wrap_lines(&p, x, y, w, &strip_marks(l), body_size, pal.fg, bold) + 6.0 * s;
            }
        }
    }

    fn congress_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let title_h = 62.0 * s;
        text(&p, egui::pos2(full.left() + 20.0 * s, content.top() + 20.0 * s), "Ewiges Glück 2026", 18.0 * s, pal.fg, true);
        icon_chevron(&p, Rect::from_center_size(egui::pos2(full.left() + 190.0 * s, content.top() + 30.0 * s), egui::vec2(22.0 * s, 22.0 * s)), pal.muted, true, false);
        let teil = Rect::from_min_size(egui::pos2(full.right() - 116.0 * s, content.top() + 14.0 * s), egui::vec2(98.0 * s, 34.0 * s));
        rounded(&p, teil, 17.0 * s, pal.bg, Some(pal.border));
        center_text(&p, teil.center(), "Nach Teil", 12.0 * s, pal.fg, false);
        hline(&p, full.left(), full.right(), content.top() + title_h, 1.0, pal.border);
        let tabs = Rect::from_min_size(egui::pos2(full.left() + 16.0 * s, content.top() + title_h + 16.0 * s), egui::vec2(full.width() - 32.0 * s, 44.0 * s));
        rounded(&p, tabs, 22.0 * s, pal.secondary, None);
        let days = ["Freitag", "Samstag", "Sonntag"];
        for (i, d) in days.iter().enumerate() {
            let seg = Rect::from_min_size(egui::pos2(tabs.left() + i as f32 * tabs.width() / 3.0, tabs.top()), egui::vec2(tabs.width() / 3.0, tabs.height()));
            if i == self.day { rounded(&p, seg.shrink(3.0 * s), 20.0 * s, pal.bg, None); }
            center_text(&p, seg.center(), d, 13.0 * s, if i == self.day { pal.fg } else { pal.muted }, i == self.day);
            if hit(ui, content, seg, ("day", i)).clicked() { self.day = i; self.scroll = 0.0; }
        }
        let head_y = tabs.bottom() + 18.0 * s;
        icon_doc(&p, Rect::from_center_size(egui::pos2(full.left() + 32.0 * s, head_y + 14.0 * s), egui::vec2(26.0 * s, 26.0 * s)), pal.muted);
        text(&p, egui::pos2(full.left() + 54.0 * s, head_y + 7.0 * s), "Notizen des Tages", 14.0 * s, pal.muted, false);
        icon_chevron(&p, Rect::from_center_size(egui::pos2(full.right() - 30.0 * s, head_y + 14.0 * s), egui::vec2(24.0 * s, 24.0 * s)), pal.muted, true, false);
        let div_y = head_y + 42.0 * s;
        hline(&p, full.left() + 18.0 * s, full.right() - 18.0 * s, div_y, 1.0, pal.border);

        let list = Rect::from_min_max(egui::pos2(full.left(), div_y), full.max);
        let mut y = list.top() + 18.0 * s - self.scroll;
        let clip = ui.painter().with_clip_rect(list);
        text(&clip, egui::pos2(full.left() + 20.0 * s, y), "VORMITTAG", 11.0 * s, pal.muted, true);
        hline(&clip, full.left() + 96.0 * s, full.right() - 20.0 * s, y + 7.0 * s, 1.0, pal.border);
        icon_chevron(&clip, Rect::from_center_size(egui::pos2(full.right() - 28.0 * s, y + 7.0 * s), egui::vec2(20.0 * s, 20.0 * s)), pal.muted, false, false);
        y += 34.0 * s;
        let parts = congress_parts()[self.day].clone();
        let mut total = 0.0;
        for part in &parts {
            let ir = Rect::from_center_size(egui::pos2(full.left() + 32.0 * s, y + 14.0 * s), egui::vec2(24.0 * s, 24.0 * s));
            match part.icon { "video" => icon_video(&clip, ir, BLUE_GREY), "music" => icon_music(&clip, ir, BLUE_GREY), _ => {} }
            let tx = full.left() + (if part.icon == "talk" { 20.0 } else { 54.0 }) * s;
            clip.text(egui::pos2(tx, y + 3.0 * s), Align2::LEFT_TOP, part.time, font(12.0 * s, false), BLUE_GREY);
            y += 24.0 * s;
            y += wrap_lines(&clip, tx, y, full.width() - tx + full.left() - 28.0 * s, part.title, 14.0 * s, pal.fg, true);
            let note = self.data.program_notes.get(part.id).cloned().unwrap_or_default();
            let nh = 56.0 * s;
            let nr = Rect::from_min_size(egui::pos2(full.left() + 26.0 * s, y + 8.0 * s), egui::vec2(full.width() - 52.0 * s, nh));
            clip.rect_filled(Rect::from_min_size(nr.min, egui::vec2(3.0 * s, nh)), 1.0 * s, ORANGE);
            if self.active_part.as_deref() == Some(part.id) {
                let mut val = note.clone();
                let r = Rect::from_min_size(egui::pos2(nr.left() + 14.0 * s, nr.top() + 6.0 * s), egui::vec2(nr.width() - 20.0 * s, nh - 10.0 * s));
                ui.put(r, egui::TextEdit::multiline(&mut val).font(font(13.0 * s, false)).frame(false));
                if val != note { self.data.program_notes.insert(part.id.to_string(), val); self.persist(); }
            } else {
                let shown = if note.is_empty() { part.note_hint.to_string() } else { short(&note, 60) };
                clip.text(egui::pos2(nr.left() + 14.0 * s, nr.top() + 10.0 * s), Align2::LEFT_TOP, &shown, font(13.0 * s, false), pal.muted);
                if hit(ui, list, nr, ("part", part.id)).clicked() { self.active_part = Some(part.id.to_string()); }
            }
            y += nh + 18.0 * s;
            hline(&clip, full.left() + 20.0 * s, full.right() - 20.0 * s, y - 4.0 * s, 1.0, pal.border);
            y += 10.0 * s;
            total += 1.0;
        }
        let _ = total;
        self.scroll = self.scroll.min((y + self.scroll - list.bottom()).max(0.0));
    }

    fn circuit_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let title_h = 52.0 * s;
        text(&p, egui::pos2(full.left() + 20.0 * s, content.top() + 16.0 * s), "Bete Gott „mit Geist und Wahrheit“", 16.0 * s, pal.fg, true);
        hline(&p, full.left(), full.right(), content.top() + title_h, 1.0, pal.border);
        let tabs = Rect::from_min_size(egui::pos2(full.left() + 16.0 * s, content.top() + title_h + 12.0 * s), egui::vec2(full.width() - 32.0 * s, 40.0 * s));
        rounded(&p, tabs, 20.0 * s, pal.secondary, None);
        for (i, d) in ["Programm", "Wiederholungsfragen"].iter().enumerate() {
            let seg = Rect::from_min_size(egui::pos2(tabs.left() + i as f32 * tabs.width() / 2.0, tabs.top()), egui::vec2(tabs.width() / 2.0, tabs.height()));
            if i == self.circuit_tab { rounded(&p, seg.shrink(3.0 * s), 18.0 * s, pal.bg, None); }
            center_text(&p, seg.center(), d, 12.0 * s, if i == self.circuit_tab { pal.fg } else { pal.muted }, i == self.circuit_tab);
            if hit(ui, content, seg, ("ctab", i)).clicked() { self.circuit_tab = i; }
        }
        let mut y = tabs.bottom() + 20.0 * s - self.scroll;
        let list = Rect::from_min_max(egui::pos2(full.left(), tabs.bottom()), full.max);
        let clip = ui.painter().with_clip_rect(list);
        clip.text(egui::pos2(full.left() + 18.0 * s, y), Align2::LEFT_TOP, "Kreiskongressprogramm 2025/2026 – mit dem Programm", font(12.0 * s, true), ORANGE);
        y += 34.0 * s;
        icon_doc(&clip, Rect::from_center_size(egui::pos2(full.left() + 32.0 * s, y + 14.0 * s), egui::vec2(26.0 * s, 26.0 * s)), pal.muted);
        clip.text(egui::pos2(full.left() + 54.0 * s, y + 7.0 * s), Align2::LEFT_TOP, "Notizen zur Versammlung", font(14.0 * s, false), pal.muted);
        y += 44.0 * s;
        hline(&clip, full.left() + 18.0 * s, full.right() - 18.0 * s, y, 1.0, pal.border);
        y += 16.0 * s;
        clip.text(egui::pos2(full.left() + 20.0 * s, y), Align2::LEFT_TOP, "VORMITTAG", font(11.0 * s, true), pal.muted);
        hline(&clip, full.left() + 96.0 * s, full.right() - 20.0 * s, y + 7.0 * s, 1.0, pal.border);
        y += 34.0 * s;
        for part in circuit_parts() {
            let ir = Rect::from_center_size(egui::pos2(full.left() + 32.0 * s, y + 14.0 * s), egui::vec2(24.0 * s, 24.0 * s));
            if part.icon == "music" { icon_music(&clip, ir, BLUE_GREY); }
            let tx = full.left() + (if part.icon == "talk" { 20.0 } else { 54.0 }) * s;
            clip.text(egui::pos2(tx, y + 3.0 * s), Align2::LEFT_TOP, part.time, font(12.0 * s, false), BLUE_GREY);
            y += 24.0 * s;
            y += wrap_lines(&clip, tx, y, full.width() - tx + full.left() - 28.0 * s, part.title, 14.0 * s, pal.fg, true);
            let note = self.data.program_notes.get(part.id).cloned().unwrap_or_default();
            let nh = 62.0 * s;
            let nr = Rect::from_min_size(egui::pos2(full.left() + 26.0 * s, y + 8.0 * s), egui::vec2(full.width() - 52.0 * s, nh));
            clip.rect_filled(Rect::from_min_size(nr.min, egui::vec2(3.0 * s, nh)), 1.0 * s, ORANGE);
            if self.active_part.as_deref() == Some(part.id) {
                let mut val = note.clone();
                let r = Rect::from_min_size(egui::pos2(nr.left() + 14.0 * s, nr.top() + 6.0 * s), egui::vec2(nr.width() - 20.0 * s, nh - 10.0 * s));
                ui.put(r, egui::TextEdit::multiline(&mut val).font(font(13.0 * s, false)).frame(false));
                if val != note { self.data.program_notes.insert(part.id.to_string(), val); self.persist(); }
            } else {
                let shown = if note.is_empty() { part.note_hint.to_string() } else { short(&note, 60) };
                clip.text(egui::pos2(nr.left() + 14.0 * s, nr.top() + 10.0 * s), Align2::LEFT_TOP, &shown, font(13.0 * s, false), pal.muted);
                if hit(ui, list, nr, ("cpart", part.id)).clicked() { self.active_part = Some(part.id.to_string()); }
            }
            y += nh + 18.0 * s;
            hline(&clip, full.left() + 20.0 * s, full.right() - 20.0 * s, y - 4.0 * s, 1.0, pal.border);
            y += 10.0 * s;
        }
        self.scroll = self.scroll.min((y + self.scroll - list.bottom()).max(0.0));
    }

    fn sidebar(&mut self, ui: &mut Ui, full: Rect) {
        let s = self.s(); let pal = self.pal();
        let panel = Rect::from_min_max(full.min, egui::pos2(full.left() + full.width() * 0.74, full.max.y));
        let p = ui.painter().clone().with_layer_id(egui::LayerId::new(egui::Order::Foreground, Id::new("sidebar")));
        p.rect_filled(Rect::from_min_max(panel.right_top(), full.max), 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
        p.rect_filled(panel, 0.0, pal.panel);
        vline(&p, panel.right(), panel.top(), panel.bottom(), 1.0, pal.border);
        logo(&p, panel.left() + 60.0 * s, panel.top() + 34.0 * s, s, pal);
        let av = Rect::from_center_size(egui::pos2(panel.right() - 90.0 * s, panel.top() + 34.0 * s), egui::vec2(40.0 * s, 40.0 * s));
        p.circle_stroke(av.center(), 19.0 * s, Stroke::new(1.4_f32, ORANGE_DARK));
        center_text(&p, av.center(), "D", 12.0 * s, BLUE_GREY, true);
        hline(&p, panel.left(), panel.right(), panel.top() + 68.0 * s, 1.0, pal.border);
        let mut y = panel.top() + 86.0 * s;
        let items = [("Aktuell", "doc"), ("Kongresse", "cal"), ("Kreiskongresse", "cal"), ("Hilfe", "help")];
        for (i, (name, kind)) in items.iter().enumerate() {
            let r = Rect::from_min_size(egui::pos2(panel.left(), y), egui::vec2(panel.width(), 64.0 * s));
            let ir = Rect::from_center_size(egui::pos2(panel.left() + 36.0 * s, r.center().y), egui::vec2(26.0 * s, 26.0 * s));
            match *kind { "doc" => icon_doc(&p, ir, pal.fg), "cal" => icon_calendar(&p, ir, pal.fg), _ => icon_help(&p, ir, pal.fg) }
            text(&p, egui::pos2(panel.left() + 62.0 * s, r.center().y - 10.0 * s), name, 14.0 * s, pal.fg, false);
            if hit(ui, full, r, ("side", i)).clicked() {
                self.sidebar = false;
                match i {
                    0 => { self.info_kind = "Aktuell".into(); self.screen = Screen::Info; }
                    1 => self.screen = Screen::Congress,
                    2 => self.screen = Screen::Circuit,
                    _ => { self.info_kind = "Hilfe".into(); self.screen = Screen::Info; }
                }
                self.scroll = 0.0;
                return;
            }
            y += 64.0 * s;
        }
        y += 20.0 * s;
        text(&p, egui::pos2(panel.left() + 22.0 * s, y), "BEREICHE", 11.0 * s, pal.muted, true);
        let sort_r = Rect::from_center_size(egui::pos2(panel.right() - 90.0 * s, y + 8.0 * s), egui::vec2(28.0 * s, 28.0 * s));
        icon_sort(&p, sort_r, pal.muted);
        let plus_r = Rect::from_center_size(egui::pos2(panel.right() - 48.0 * s, y + 8.0 * s), egui::vec2(28.0 * s, 28.0 * s));
        icon_plus(&p, plus_r, pal.muted);
        y += 32.0 * s;
        if hit(ui, full, sort_r, "sort").clicked() {
            let n = self.data.categories.len();
            for (i, c) in self.data.categories.iter_mut().enumerate() { c.sort_order = n - 1 - i; }
            self.data.categories.reverse();
            self.persist();
            self.status = "Bereiche neu geordnet".into();
        }
        if hit(ui, full, plus_r, "add_cat").clicked() {
            let id = format!("cat-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
            self.data.categories.push(Category { id, name: "Neuer Bereich".into(), sort_order: self.data.categories.len() });
            self.persist();
            self.status = "Bereich hinzugefügt".into();
        }
        let cats = self.data.categories.clone();
        for (i, c) in cats.iter().enumerate() {
            let r = Rect::from_min_size(egui::pos2(panel.left() + 14.0 * s, y), egui::vec2(panel.width() - 28.0 * s, 56.0 * s));
            let active = self.selected_cat.as_deref() == Some(c.id.as_str());
            if active { rounded(&p, r, 12.0 * s, ORANGE, None); }
            let col = if active { Color32::WHITE } else { pal.fg };
            icon_folder(&p, Rect::from_center_size(egui::pos2(panel.left() + 40.0 * s, r.center().y), egui::vec2(24.0 * s, 24.0 * s)), col);
            text(&p, egui::pos2(panel.left() + 66.0 * s, r.center().y - 9.0 * s), &short(&c.name, 24), 14.0 * s, col, active);
            if hit(ui, full, r, ("cat", i)).clicked() {
                self.selected_cat = if active { None } else { Some(c.id.clone()) };
                self.screen = Screen::Notes; self.sidebar = false; self.scroll = 0.0;
                return;
            }
            y += 60.0 * s;
        }
        y += 16.0 * s;
        hline(&p, panel.left() + 20.0 * s, panel.right() - 20.0 * s, y, 1.0, pal.border);
        y += 18.0 * s;
        let badge = Rect::from_min_size(egui::pos2(panel.left() + 20.0 * s, y), egui::vec2(panel.width() - 40.0 * s, 34.0 * s));
        rounded(&p, badge, 17.0 * s, Color32::from_rgba_unmultiplied(255, 112, 41, 45), Some(ORANGE_DARK));
        center_text(&p, badge.center(), "Premium freigeschaltet", 12.0 * s, ORANGE, true);
        y += 46.0 * s;
        for (i, label) in ["Einstellungen", "Daten exportieren", "Daten importieren"].iter().enumerate() {
            let r = Rect::from_min_size(egui::pos2(panel.left() + 20.0 * s, y), egui::vec2(panel.width() - 40.0 * s, 40.0 * s));
            text(&p, egui::pos2(r.left() + 8.0 * s, r.center().y - 8.0 * s), label, 13.0 * s, pal.fg, false);
            if hit(ui, full, r, ("side-action", i)).clicked() {
                self.sidebar = false;
                match i {
                    0 => self.screen = Screen::Settings,
                    1 => { self.dialog_path = default_export_path(); self.dialog = Some(FMode::Export); }
                    _ => { self.dialog_path = default_export_path(); self.dialog = Some(FMode::Import); }
                }
                return;
            }
            y += 40.0 * s;
        }
        let outside = Rect::from_min_max(panel.right_top(), full.max);
        if hit(ui, full, outside, "close_sidebar").clicked() { self.sidebar = false; }
    }

    fn settings_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        let mut y = content.top() + 18.0 * s - self.scroll;
        let clip = ui.painter().with_clip_rect(content);
        let back = Rect::from_center_size(egui::pos2(full.left() + 28.0 * s, content.top() + 24.0 * s), egui::vec2(32.0 * s, 32.0 * s));
        icon_chevron(&clip, back, pal.fg, false, true);
        clip.text(egui::pos2(full.left() + 56.0 * s, content.top() + 12.0 * s), Align2::LEFT_TOP, "Einstellungen", font(18.0 * s, true), pal.fg);
        if hit(ui, content, back, "settings_back").clicked() { self.screen = Screen::Notes; self.scroll = 0.0; return; }
        y += 52.0 * s;
        let badge = Rect::from_min_size(egui::pos2(full.left() + 20.0 * s, y), egui::vec2(full.width() - 40.0 * s, 52.0 * s));
        rounded(&clip, badge, 12.0 * s, Color32::from_rgba_unmultiplied(255, 112, 41, 38), Some(ORANGE_DARK));
        clip.text(egui::pos2(badge.left() + 14.0 * s, badge.top() + 8.0 * s), Align2::LEFT_TOP, "Premium freigeschaltet", font(14.0 * s, true), ORANGE);
        clip.text(egui::pos2(badge.left() + 14.0 * s, badge.top() + 28.0 * s), Align2::LEFT_TOP, "Ohne Konto · ohne Cloud · ohne Bezahlung", font(11.0 * s, false), pal.muted);
        y += 68.0 * s;
        clip.text(egui::pos2(full.left() + 20.0 * s, y), Align2::LEFT_TOP, "Freigeschaltete Funktionen", font(12.0 * s, true), pal.muted);
        y += 26.0 * s;
        for f in ["Integrierte Bibelverse", "Kongress- und Kreiskongressprogramme", "Eigene Bereiche", "Unbegrenzte Notizen", "Zeichnen & Formatieren"] {
            clip.text(egui::pos2(full.left() + 24.0 * s, y), Align2::LEFT_TOP, "✓", font(13.0 * s, true), ORANGE);
            clip.text(egui::pos2(full.left() + 46.0 * s, y), Align2::LEFT_TOP, f, font(13.0 * s, false), pal.fg);
            y += 24.0 * s;
        }
        y += 14.0 * s;
        hline(&clip, full.left() + 20.0 * s, full.right() - 20.0 * s, y, 1.0, pal.border);
        y += 20.0 * s;
        // Schriftgröße
        clip.text(egui::pos2(full.left() + 20.0 * s, y), Align2::LEFT_TOP, "Schriftgröße der Notizen", font(14.0 * s, true), pal.fg);
        let minus = Rect::from_center_size(egui::pos2(full.right() - 100.0 * s, y + 10.0 * s), egui::vec2(32.0 * s, 32.0 * s));
        let plus = Rect::from_center_size(egui::pos2(full.right() - 36.0 * s, y + 10.0 * s), egui::vec2(32.0 * s, 32.0 * s));
        rounded(&clip, minus, 8.0 * s, pal.secondary, Some(pal.border));
        rounded(&clip, plus, 8.0 * s, pal.secondary, Some(pal.border));
        center_text(&clip, minus.center(), "−", 16.0 * s, pal.fg, true);
        icon_plus(&clip, plus, pal.fg);
        center_text(&clip, egui::pos2(full.right() - 68.0 * s, y + 10.0 * s), &format!("{}", self.note_font() as i32), 13.0 * s, pal.fg, true);
        if hit(ui, content, minus, "font-").clicked() { self.data.prefs.font_idx = self.data.prefs.font_idx.saturating_sub(1); self.persist(); }
        if hit(ui, content, plus, "font+").clicked() { self.data.prefs.font_idx = (self.data.prefs.font_idx + 1).min(6); self.persist(); }
        y += 48.0 * s;
        clip.text(egui::pos2(full.left() + 20.0 * s, y), Align2::LEFT_TOP, "Größe der Oberfläche", font(14.0 * s, true), pal.fg);
        let minus2 = Rect::from_center_size(egui::pos2(full.right() - 100.0 * s, y + 10.0 * s), egui::vec2(32.0 * s, 32.0 * s));
        let plus2 = Rect::from_center_size(egui::pos2(full.right() - 36.0 * s, y + 10.0 * s), egui::vec2(32.0 * s, 32.0 * s));
        rounded(&clip, minus2, 8.0 * s, pal.secondary, Some(pal.border));
        rounded(&clip, plus2, 8.0 * s, pal.secondary, Some(pal.border));
        center_text(&clip, minus2.center(), "−", 16.0 * s, pal.fg, true);
        icon_plus(&clip, plus2, pal.fg);
        center_text(&clip, egui::pos2(full.right() - 68.0 * s, y + 10.0 * s), &format!("{}%", (self.prefs_scale() * 100.0) as i32), 12.0 * s, pal.fg, true);
        if hit(ui, content, minus2, "scale-").clicked() { self.data.prefs.scale_idx = self.data.prefs.scale_idx.saturating_sub(1); self.persist(); }
        if hit(ui, content, plus2, "scale+").clicked() { self.data.prefs.scale_idx = (self.data.prefs.scale_idx + 1).min(4); self.persist(); }
        y += 48.0 * s;
        let theme = Rect::from_min_size(egui::pos2(full.left() + 20.0 * s, y), egui::vec2(full.width() - 40.0 * s, 40.0 * s));
        rounded(&clip, theme, 10.0 * s, pal.secondary, Some(pal.border));
        clip.text(egui::pos2(theme.left() + 14.0 * s, theme.center().y - 8.0 * s), Align2::LEFT_TOP, if self.data.prefs.dark { "Dunkles Design" } else { "Helles Design" }, font(13.0 * s, false), pal.fg);
        if hit(ui, content, theme, "theme").clicked() { self.data.prefs.dark = !self.data.prefs.dark; self.persist(); }
        y += 56.0 * s;
        hline(&clip, full.left() + 20.0 * s, full.right() - 20.0 * s, y, 1.0, pal.border);
        y += 20.0 * s;
        clip.text(egui::pos2(full.left() + 20.0 * s, y), Align2::LEFT_TOP, "Daten", font(14.0 * s, true), pal.fg);
        y += 30.0 * s;
        for (i, label) in ["Daten exportieren", "Daten importieren"].iter().enumerate() {
            let b = Rect::from_min_size(egui::pos2(full.left() + 20.0 * s, y), egui::vec2(full.width() - 40.0 * s, 42.0 * s));
            rounded(&clip, b, 10.0 * s, if i == 0 { ORANGE } else { pal.secondary }, if i == 0 { None } else { Some(pal.border) });
            center_text(&clip, b.center(), label, 13.0 * s, if i == 0 { Color32::WHITE } else { pal.fg }, true);
            if hit(ui, content, b, ("data-btn", i)).clicked() {
                self.dialog_path = default_export_path();
                self.dialog = Some(if i == 0 { FMode::Export } else { FMode::Import });
                return;
            }
            y += 52.0 * s;
        }
        y += 4.0 * s;
        wrap_lines(&clip, full.left() + 20.0 * s, y, full.width() - 40.0 * s, "Alles bleibt auf diesem Gerät. Mit Export und Import nimmst du deine Daten ohne Konto mit.", 12.0 * s, pal.muted, false);
        self.scroll = self.scroll.min((y + self.scroll + 60.0 * s - content.bottom()).max(0.0));
    }

    fn info_screen(&mut self, ui: &mut Ui, full: Rect, content: Rect) {
        let s = self.s(); let pal = self.pal(); let p = ui.painter().clone();
        text(&p, egui::pos2(full.left() + 20.0 * s, content.top() + 20.0 * s), &self.info_kind.clone(), 20.0 * s, pal.fg, true);
        hline(&p, full.left() + 20.0 * s, full.right() - 20.0 * s, content.top() + 58.0 * s, 1.0, pal.border);
        let mut y = content.top() + 76.0 * s;
        let lines = if self.info_kind == "Hilfe" {
            vec!["Notizen anlegen, suchen und in Bereichen ordnen.", "Kongressprogramme mit eigenen Notizen je Programmpunkt.", "Bibelverse direkt in der Notiz.", "Alle Daten lokal, ohne Anmeldung.", "Über Einstellungen Daten exportieren oder importieren."]
        } else {
            vec!["Willkommen bei deinen theokratischen Notizen.", "Alle Premium-Funktionen sind freigeschaltet.", "Kein Cloud-Konto, keine Synchronisierung über das Internet.", "Zuletzt bearbeitete Notizen erscheinen in der Liste."]
        };
        for (i, l) in lines.iter().enumerate() {
            p.circle_filled(egui::pos2(full.left() + 26.0 * s, y + 8.0 * s), 2.5 * s, ORANGE);
            y += wrap_lines(&p, full.left() + 40.0 * s, y, full.width() - 66.0 * s, l, 13.0 * s, pal.fg, i == 0) + 12.0 * s;
        }
    }

    fn file_dialog(&mut self, ui: &mut Ui, full: Rect, mode: FMode) {
        let s = self.s(); let pal = self.pal();
        let p = ui.painter().clone().with_layer_id(egui::LayerId::new(egui::Order::Foreground, Id::new("dialog")));
        p.rect_filled(full, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 165));
        let r = Rect::from_center_size(full.center(), egui::vec2((full.width() - 40.0 * s).min(400.0 * s), 220.0 * s));
        rounded(&p, r, 14.0 * s, pal.panel, Some(pal.border));
        p.text(egui::pos2(r.left() + 18.0 * s, r.top() + 16.0 * s), Align2::LEFT_TOP, if mode == FMode::Export { "Daten exportieren" } else { "Daten importieren" }, font(16.0 * s, true), pal.fg);
        let hint = if mode == FMode::Export { "Speichert Notizen, Bereiche, Programmnotizen und Einstellungen als Datei." } else { "Liest eine zuvor exportierte Datei und ersetzt die lokalen Daten." };
        wrap_lines(&p, r.left() + 18.0 * s, r.top() + 46.0 * s, r.width() - 36.0 * s, hint, 12.0 * s, pal.muted, false);
        let field = Rect::from_min_size(egui::pos2(r.left() + 18.0 * s, r.top() + 96.0 * s), egui::vec2(r.width() - 36.0 * s, 34.0 * s));
        rounded(ui.painter(), field, 8.0 * s, pal.bg, Some(pal.border));
        ui.put(field.shrink(4.0 * s), egui::TextEdit::singleline(&mut self.dialog_path).font(font(12.0 * s, false)).frame(false));
        let cancel = Rect::from_min_size(egui::pos2(r.left() + 18.0 * s, r.bottom() - 52.0 * s), egui::vec2((r.width() - 48.0 * s) / 2.0, 38.0 * s));
        let ok = Rect::from_min_size(egui::pos2(cancel.right() + 12.0 * s, cancel.top()), egui::vec2(cancel.width(), 38.0 * s));
        rounded(&p, cancel, 10.0 * s, pal.secondary, Some(pal.border));
        rounded(&p, ok, 10.0 * s, ORANGE, None);
        center_text(&p, cancel.center(), "Abbrechen", 13.0 * s, pal.fg, true);
        center_text(&p, ok.center(), "Ausführen", 13.0 * s, Color32::WHITE, true);
        if hit(ui, full, cancel, "dlg-cancel").clicked() { self.dialog = None; return; }
        if hit(ui, full, ok, "dlg-ok").clicked() {
            let path = expand_home(&self.dialog_path);
            match mode {
                FMode::Export => {
                    self.status = match serde_json::to_string_pretty(&self.data).map(|s| std::fs::write(&path, s)) {
                        Ok(Ok(())) => "Daten exportiert".into(),
                        _ => "Export fehlgeschlagen".into(),
                    };
                }
                FMode::Import => {
                    self.status = match std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<Data>(&s).ok()) {
                        Some(d) if d.version >= 1 && !d.categories.is_empty() => {
                            self.data = d;
                            self.data.prefs.premium = true;
                            self.persist();
                            self.scroll = 0.0;
                            "Daten importiert".into()
                        }
                        _ => "Import fehlgeschlagen".into(),
                    };
                }
            }
            self.dialog = None;
        }
    }
}
fn expand_home(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("~/") {
        format!("{}/{}", std::env::var("HOME").unwrap_or_else(|_| ".".into()), rest)
    } else { p.to_string() }
}
fn strip_marks(s: &str) -> String { s.replace("**", "").replace('*', "").replace("__", "") }
fn is_verse_ref(s: &str) -> bool {
    let books = ["Sprüche", "Psalm", "Johannes", "Matthäus", "Lukas", "Markus", "Römer", "1. Korinther", "Hebräer", "Jesaja", "1. Mose", "Offenbarung"];
    if !books.iter().any(|b| s.starts_with(b)) { return false; }
    let tail = s.split_whitespace().last().unwrap_or("");
    let mut it = tail.split(':');
    it.next().map(|c| c.chars().all(|ch| ch.is_ascii_digit())).unwrap_or(false) && it.next().map(|v| v.chars().all(|ch| ch.is_ascii_digit())).unwrap_or(false)
}

// ---------------------------------------------------------------- Einstieg
pub fn run(screenshot: Option<String>) -> eframe::Result<()> {
    let shot = screenshot.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Theokratische Notizen")
        .with_inner_size([540.0, 960.0])
        .with_min_inner_size([380.0, 600.0])
        .with_resizable(true)
        .with_active(!shot);
    #[cfg(target_os = "windows")]
    if shot { viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom); }
    let mut options = NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if shot {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }
    let app = screenshot.clone();
    eframe::run_native(
        "Theokratische Notizen",
        options,
        Box::new(move |cc| Ok(Box::new(JwApp::new(cc, app)))),
    )
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    // Der gleiche Rust/egui-Code läuft auf Android als NativeActivity.
    let mut viewport = egui::ViewportBuilder::default().with_title("Theokratische Notizen");
    let mut options = NativeOptions { viewport, ..Default::default() };
    options.event_loop_builder = Some(Box::new(move |builder| { builder.with_android_app(app); }));
    let _ = eframe::run_native(
        "Theokratische Notizen",
        options,
        Box::new(|cc| Ok(Box::new(JwApp::new(cc, None)))),
    );
}
