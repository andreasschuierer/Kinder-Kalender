//! iCal- (.ics) und PDF-Export. Das PDF wird ohne Zusatzbibliothek direkt geschrieben.

use crate::holidays::{self, Category};
use crate::model::{self, DayInfo, P, Plan, Stats};
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use std::fmt::Write as _;

// ---------------------------------------------------------------- iCal

const VTIMEZONE: &str = "BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n";

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

fn fold(line: &str, out: &mut String) {
    let mut count = 0;
    for ch in line.chars() {
        let l = ch.len_utf8();
        if count + l > 73 {
            out.push_str("\r\n ");
            count = 1;
        }
        out.push(ch);
        count += l;
    }
    out.push_str("\r\n");
}

pub fn ical(plan: &Plan, days: &[DayInfo], only: Option<P>) -> String {
    let mut s = String::new();
    s.push_str("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Kinder Kalender//DE\r\nCALSCALE:GREGORIAN\r\nMETHOD:PUBLISH\r\n");
    fold("X-WR-CALNAME:Kinder Kalender", &mut s);
    s.push_str("X-WR-TIMEZONE:Europe/Berlin\r\n");
    if !plan.ical_all_day {
        s.push_str(VTIMEZONE);
    }
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    for (start, end, who, notes) in model::blocks(days) {
        if let Some(o) = only {
            if o != who {
                continue;
            }
        }
        let title = plan.ical_title.replace("{name}", plan.name(who));
        s.push_str("BEGIN:VEVENT\r\n");
        fold(
            &format!("UID:kk-{}-{}-{}@kinderkalender", start.format("%Y%m%d"), end.format("%Y%m%d"), who.idx()),
            &mut s,
        );
        s.push_str(&format!("DTSTAMP:{stamp}\r\n"));
        if plan.ical_all_day {
            s.push_str(&format!("DTSTART;VALUE=DATE:{}\r\n", start.format("%Y%m%d")));
            s.push_str(&format!("DTEND;VALUE=DATE:{}\r\n", end.format("%Y%m%d")));
        } else {
            let hm = |d: NaiveDate| {
                let (h, m) = plan.handover_hm(d);
                format!("{h:02}{m:02}00")
            };
            s.push_str(&format!("DTSTART;TZID=Europe/Berlin:{}T{}\r\n", start.format("%Y%m%d"), hm(start)));
            s.push_str(&format!("DTEND;TZID=Europe/Berlin:{}T{}\r\n", end.format("%Y%m%d"), hm(end)));
        }
        fold(&format!("SUMMARY:{}", esc(&title)), &mut s);
        let mut desc = format!(
            "Übergabe {} um {} Uhr, Rückgabe {} um {} Uhr.",
            start.format("%d.%m."),
            plan.handover_at(start),
            end.format("%d.%m."),
            plan.handover_at(end)
        );
        if !notes.is_empty() {
            desc.push_str(&format!("\n{}", notes.join(", ")));
        }
        fold(&format!("DESCRIPTION:{}", esc(&desc)), &mut s);
        s.push_str("TRANSP:TRANSPARENT\r\n");
        if plan.ical_alarm && !plan.ical_all_day {
            s.push_str("BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT1H\r\n");
            fold(&format!("DESCRIPTION:Übergabe: {}", esc(&title)), &mut s);
            s.push_str("END:VALARM\r\n");
        }
        s.push_str("END:VEVENT\r\n");
    }
    // Tagesbesuche ohne Übernachtung als eigene Termine
    for di in days {
        let Some(v) = di.visit else { continue };
        if only.is_some_and(|o| o != v.who) {
            continue;
        }
        let title = format!("{} (tagsüber)", plan.ical_title.replace("{name}", plan.name(v.who)));
        let d = di.date.format("%Y%m%d");
        s.push_str("BEGIN:VEVENT\r\n");
        fold(&format!("UID:kk-besuch-{d}-{}@kinderkalender", v.who.idx()), &mut s);
        s.push_str(&format!("DTSTAMP:{stamp}\r\n"));
        if plan.ical_all_day {
            s.push_str(&format!("DTSTART;VALUE=DATE:{d}\r\n"));
            s.push_str(&format!("DTEND;VALUE=DATE:{}\r\n", (di.date + Duration::days(1)).format("%Y%m%d")));
        } else {
            s.push_str(&format!("DTSTART;TZID=Europe/Berlin:{d}T{:02}{:02}00\r\n", v.from.0, v.from.1));
            s.push_str(&format!("DTEND;TZID=Europe/Berlin:{d}T{:02}{:02}00\r\n", v.to.0, v.to.1));
        }
        fold(&format!("SUMMARY:{}", esc(&title)), &mut s);
        fold(
            &format!(
                "DESCRIPTION:{}",
                esc(&format!("Ganzer Tag bei {} ({}), ohne Übernachtung – die Nacht bleibt bei {}.", plan.name(v.who), v.time_text(), plan.name(di.who)))
            ),
            &mut s,
        );
        s.push_str("TRANSP:TRANSPARENT\r\nEND:VEVENT\r\n");
    }
    s.push_str("END:VCALENDAR\r\n");
    s
}

// ---------------------------------------------------------------- PDF

const W: f32 = 841.89;
const H: f32 = 595.28;

fn helv_width(c: char) -> f32 {
    let base = match c {
        'ä' | 'á' | 'à' => 'a',
        'ö' | 'ó' => 'o',
        'ü' | 'ú' => 'u',
        'Ä' => 'A',
        'Ö' => 'O',
        'Ü' => 'U',
        'é' | 'è' => 'e',
        'ß' => 'b',
        _ => c,
    };
    let w = match base {
        ' ' | '!' | ',' | '.' | '/' | ':' | ';' | 'I' | '[' | ']' | '\\' | 'f' | 't' => 278,
        '"' => 355,
        '\'' => 191,
        '(' | ')' | '-' | 'r' | '`' => 333,
        '*' => 389,
        '+' | '<' | '=' | '>' | '~' => 584,
        '%' => 889,
        '&' => 667,
        '@' => 1015,
        '0'..='9' | '#' | '$' | '?' | '_' => 556,
        'A' | 'B' | 'E' | 'K' | 'P' | 'S' | 'V' | 'X' | 'Y' => 667,
        'C' | 'D' | 'H' | 'N' | 'R' | 'U' => 722,
        'F' | 'T' | 'Z' => 611,
        'G' | 'O' | 'Q' => 778,
        'J' | 'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' => 500,
        'L' => 556,
        'M' | 'm' => 833,
        'W' => 944,
        'i' | 'j' | 'l' => 222,
        'w' => 722,
        '–' => 556,
        '·' => 278,
        _ => 556,
    };
    w as f32 / 1000.0
}

pub fn text_width(s: &str, size: f32, bold: bool) -> f32 {
    s.chars().map(helv_width).sum::<f32>() * size * if bold { 1.06 } else { 1.0 }
}

fn winansi(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let b: u32 = match c {
            '–' => 0x96,
            '—' => 0x97,
            '€' => 0x80,
            '„' => 0x84,
            '“' => 0x93,
            '”' => 0x94,
            '·' => 0xB7,
            c if (c as u32) < 256 => c as u32,
            _ => b'?' as u32,
        };
        match b {
            0x28 | 0x29 | 0x5C => {
                out.push('\\');
                out.push(char::from_u32(b).unwrap());
            }
            0x20..=0x7E => out.push(char::from_u32(b).unwrap()),
            _ => {
                let _ = write!(out, "\\{:03o}", b);
            }
        }
    }
    out
}

struct Page {
    c: String,
}

type Rgb = [u8; 3];

fn f(c: Rgb) -> String {
    format!("{:.3} {:.3} {:.3}", c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0)
}

#[allow(dead_code)]
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

const INK: Rgb = [30, 32, 48];
const MUTED: Rgb = [120, 124, 145];
const LINE: Rgb = [226, 228, 238];
const WHITE: Rgb = [255, 255, 255];
const FERIEN: Rgb = [245, 194, 60];

impl Page {
    fn new() -> Self {
        Page { c: String::new() }
    }
    /// y von oben gemessen.
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Rgb) {
        let _ = write!(self.c, "{} rg\n", f(fill));
        self.rr_path(x, y, w, h, r);
        self.c.push_str("f\n");
    }
    /// Übergabetag: Zelle diagonal geteilt – oben links `before`, unten rechts `after`.
    fn split_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, before: Rgb, after: Rgb) {
        self.rect(x, y, w, h, r, after);
        self.c.push_str("q\n");
        self.rr_path(x, y, w, h, r);
        let (x0, y0, x1, y1) = (x, H - y - h, x + w, H - y);
        let _ = write!(
            self.c,
            "W n {} rg {x0:.2} {y1:.2} m {x1:.2} {y1:.2} l {x0:.2} {y0:.2} l h f\n1 1 1 RG 0.7 w {x1:.2} {y1:.2} m {x0:.2} {y0:.2} l S\nQ\n",
            f(before)
        );
    }
    fn rr_path(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let y = H - y - h;
        let r = r.min(w / 2.0).min(h / 2.0);
        let k = 0.5523 * r;
        if r <= 0.1 {
            let _ = write!(self.c, "{x:.2} {y:.2} {w:.2} {h:.2} re\n");
            return;
        }
        let (x0, y0, x1, y1) = (x, y, x + w, y + h);
        let _ = write!(
            self.c,
            "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c h\n",
            x0 + r, y0,
            x1 - r, y0,
            x1 - r + k, y0, x1, y0 + r - k, x1, y0 + r,
            x1, y1 - r,
            x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1,
            x0 + r, y1,
            x0 + r - k, y1, x0, y1 - r + k, x0, y1 - r,
            x0, y0 + r,
            x0, y0 + r - k, x0 + r - k, y0, x0 + r, y0
        );
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, fill: Rgb) {
        self.rect(cx - r, cy - r, 2.0 * r, 2.0 * r, r, fill);
    }
    fn text(&mut self, x: f32, y: f32, size: f32, bold: bool, color: Rgb, s: &str) {
        let font = if bold { "F2" } else { "F1" };
        let _ = write!(
            self.c,
            "BT {} rg /{font} {size:.1} Tf 1 0 0 1 {x:.2} {:.2} Tm ({}) Tj ET\n",
            f(color),
            H - y,
            winansi(s)
        );
    }
    fn text_c(&mut self, cx: f32, y: f32, size: f32, bold: bool, color: Rgb, s: &str) {
        let w = text_width(s, size, bold);
        self.text(cx - w / 2.0, y, size, bold, color, s);
    }
    fn text_r(&mut self, rx: f32, y: f32, size: f32, bold: bool, color: Rgb, s: &str) {
        let w = text_width(s, size, bold);
        self.text(rx - w, y, size, bold, color, s);
    }
}

const MONTHS: [&str; 12] = [
    "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober",
    "November", "Dezember",
];

pub fn month_name(m0: usize) -> &'static str {
    MONTHS[m0]
}

pub fn pdf(plan: &Plan, year: i32) -> Vec<u8> {
    let from = model::d(year, 1, 1);
    let to = model::d(year, 12, 31);
    let to_ext = if plan.include_next_january { model::d(year + 1, 1, 31) } else { to };
    let all = plan.compute(from, to_ext);
    let days: Vec<DayInfo> = all.iter().filter(|d| d.date.year() == year).cloned().collect();
    let st = model::stats(&days);
    let ca = plan.parents[0].color;
    let cb = plan.parents[1].color;
    let col = |p: P| if p == P::A { ca } else { cb };

    // ---------- Seite 1: Jahreskalender
    let mut p1 = Page::new();
    p1.rect(0.0, 0.0, W, H, 0.0, [247, 248, 252]);
    p1.text(32.0, 46.0, 22.0, true, INK, &format!("Kinder Kalender {year}"));
    p1.text(
        32.0,
        64.0,
        9.5,
        false,
        MUTED,
        &format!(
            "{} · Übergabe standardmäßig um {} Uhr · {} Übergaben im Jahr{} · erstellt am {}",
            plan.bundesland.name(),
            plan.handover(),
            st.handovers,
            if plan.include_next_january { format!(" · mit Januar {} zur Vorausplanung", year + 1) } else { String::new() },
            chrono::Local::now().format("%d.%m.%Y")
        ),
    );
    // Legende rechts
    let mut lx = W - 32.0;
    for p in [P::B, P::A] {
        let label = format!("{}  {:.0} %", plan.name(p), Stats::pct(st.total, p));
        let w = text_width(&label, 11.0, true) + 34.0;
        lx -= w;
        p1.rect(lx, 30.0, w - 8.0, 26.0, 13.0, WHITE);
        p1.circle(lx + 14.0, 43.0, 5.5, col(p));
        p1.text(lx + 25.0, 47.0, 11.0, true, INK, &label);
    }

    let gx = 32.0;
    let gy = 82.0;
    // 12 Monate (4 Spalten) oder 13 mit Januar des Folgejahres (5 Spalten)
    let mut months: Vec<(i32, usize)> = (0..12).map(|m| (year, m)).collect();
    if plan.include_next_january {
        months.push((year + 1, 0));
    }
    let cols = if months.len() > 12 { 5 } else { 4 };
    let gap = if cols == 5 { 9.0 } else { 12.0 };
    let mw = (W - 64.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let mh = 150.0;
    for (slot, &(my, m)) in months.iter().enumerate() {
        let x = gx + (slot % cols) as f32 * (mw + gap);
        let y = gy + (slot / cols) as f32 * (mh + 8.0);
        p1.rect(x, y, mw, mh - 4.0, 8.0, WHITE);
        let title = if my == year { MONTHS[m].to_string() } else { format!("{} {}", MONTHS[m], my) };
        p1.text(x + 10.0, y + 16.0, 10.5, true, INK, &title);
        let mut ms = [0u32; 2];
        for di in all.iter().filter(|d| d.date.year() == my && d.date.month0() as usize == m) {
            ms[di.who.idx()] += 1;
        }
        let cnt = if cols == 5 { format!("{}:{}", ms[0], ms[1]) } else { format!("{} {} · {} {}", plan.name(P::A), ms[0], plan.name(P::B), ms[1]) };
        p1.text_r(x + mw - 10.0, y + 16.0, 7.5, false, MUTED, &cnt);
        let cw = (mw - 20.0) / 7.0;
        let ch = 17.5;
        for (i, wd) in ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"].iter().enumerate() {
            p1.text_c(x + 10.0 + cw * (i as f32 + 0.5), y + 29.0, 6.5, false, MUTED, wd);
        }
        let first = model::d(my, m as u32 + 1, 1);
        let off = first.weekday().num_days_from_monday() as usize;
        for di in all.iter().filter(|di| di.date.year() == my && di.date.month0() as usize == m) {
            let k = off + di.date.day0() as usize;
            let cx = x + 10.0 + cw * (k % 7) as f32;
            let cy = y + 34.0 + ch * (k / 7) as f32;
            let base = col(di.who);
            // volle Farbe für jeden Tag; Schulferien mit gelbem Rahmen
            let inset = if di.ferien.is_some() {
                p1.rect(cx + 0.3, cy + 0.3, cw - 0.6, ch - 0.6, 3.6, FERIEN);
                1.5
            } else {
                1.0
            };
            let (bx, by, bw, bh) = (cx + inset, cy + inset, cw - 2.0 * inset, ch - 2.0 * inset);
            match di.handover_from {
                Some(prev) => p1.split_rect(bx, by, bw, bh, 2.8, col(prev), base),
                None => p1.rect(bx, by, bw, bh, 2.8, base),
            }
            let tc = WHITE;
            p1.text_c(
                cx + cw / 2.0,
                cy + ch / 2.0 + 3.0,
                7.5,
                di.feiertag.is_some() || di.date.weekday() == Weekday::Sun,
                tc,
                &format!("{}", di.date.day()),
            );
            if !di.birthdays.is_empty() {
                p1.circle(cx + cw - 4.5, cy + 4.5, 2.4, WHITE);
                p1.circle(cx + cw - 4.5, cy + 4.5, 1.6, [255, 184, 36]);
            }
            if !di.appointments.is_empty() {
                p1.rect(cx + 3.5, cy + ch - 4.5, cw - 7.0, 1.4, 0.7, WHITE);
            }
            if di.handover_from.is_some() && plan.handover_times.contains_key(&di.date) {
                // kleine Uhr: eigene Übergabezeit
                let (ux, uy) = (cx + cw - 4.8, cy + ch - 4.8);
                p1.circle(ux, uy, 2.4, WHITE);
                let _ = write!(p1.c, "{} RG 0.6 w {ux:.2} {:.2} m {ux:.2} {:.2} l S {ux:.2} {:.2} m {:.2} {:.2} l S\n", f(INK), H - uy, H - uy + 1.5, H - uy, ux + 1.2, H - uy);
            }
            if let Some(v) = di.visit {
                // Tagesbesuch: kleines Band oben in der Farbe des anderen Elternteils
                p1.rect(cx + cw / 2.0 - 4.5, cy + 1.4, 9.0, 3.8, 1.9, WHITE);
                p1.rect(cx + cw / 2.0 - 3.5, cy + 2.2, 7.0, 2.2, 1.1, col(v.who));
            }
            if di.feiertag.is_some() {
                p1.circle(cx + 4.5, cy + 4.5, 2.2, WHITE);
                p1.circle(cx + 4.5, cy + 4.5, 1.5, [40, 180, 120]);
            }
        }
    }
    // Fußzeile
    let fy = H - 24.0;
    let mut fx = 32.0;
    let ho_label = format!("Übergabetag (Wechsel um {} Uhr)", plan.handover());
    let la = format!("Kids bei {}", plan.name(P::A));
    let lb = format!("Kids bei {}", plan.name(P::B));
    let legend: [(Rgb, &str, u8); 8] = [
        (ca, la.as_str(), 0),
        (cb, lb.as_str(), 0),
        (ca, ho_label.as_str(), 3),
        (FERIEN, "Schulferien", 4),
        ([255, 190, 40], "Geburtstag", 1),
        ([40, 180, 120], "Feiertag", 1),
        (INK, "Fester Termin", 2),
        (cb, "Tagsüber ohne Übernachtung", 5),
    ];
    for (c, t, kind) in legend {
        match kind {
            0 => p1.rect(fx, fy - 8.0, 14.0, 10.0, 2.5, c),
            1 => p1.circle(fx + 5.0, fy - 3.0, 3.0, c),
            3 => p1.split_rect(fx, fy - 8.0, 14.0, 10.0, 2.5, ca, cb),
            5 => {
                p1.rect(fx, fy - 8.0, 14.0, 10.0, 2.5, ca);
                p1.rect(fx + 2.5, fy - 7.2, 9.0, 3.8, 1.9, WHITE);
                p1.rect(fx + 3.5, fy - 6.4, 7.0, 2.2, 1.1, c);
            }
            4 => {
                p1.rect(fx - 0.8, fy - 8.8, 15.6, 11.6, 3.2, FERIEN);
                p1.rect(fx + 0.6, fy - 7.4, 12.8, 8.8, 2.2, [200, 202, 214]);
            }
            _ => p1.rect(fx, fy - 3.5, 12.0, 1.6, 0.8, c),
        }
        p1.text(fx + 18.0, fy, 8.0, false, MUTED, t);
        fx += text_width(t, 8.0, false) + 26.0;
    }

    // Gemeinsame Bestätigung
    if let (Some(a), Some(b)) = (plan.approved_by(P::A), plan.approved_by(P::B)) {
        let txt = format!(
            "Gemeinsam bestätigt: {} am {} · {} am {}",
            plan.name(P::A),
            a.at.split(' ').next().unwrap_or(""),
            plan.name(P::B),
            b.at.split(' ').next().unwrap_or("")
        );
        let w = text_width(&txt, 8.5, true) + 34.0;
        p1.rect(W - 32.0 - w, 64.0 - 2.0, w, 18.0, 9.0, [226, 246, 236]);
        p1.circle(W - 32.0 - w + 13.0, 71.0, 3.5, [34, 177, 116]);
        p1.text(W - 32.0 - w + 22.0, 74.5, 8.5, true, [20, 120, 80], &txt);
    }

    // ---------- Seite 2: Auswertung
    let mut p2 = Page::new();
    p2.rect(0.0, 0.0, W, H, 0.0, [247, 248, 252]);
    p2.text(32.0, 46.0, 22.0, true, INK, &format!("Aufteilung {year} im Überblick"));
    p2.text(32.0, 64.0, 9.5, false, MUTED, "Ein Tag zählt als Übernachtung ab der Übergabezeit.");

    // Karte: Verteilung
    let (cx0, cy0, cw0) = (32.0, 84.0, 380.0);
    p2.rect(cx0, cy0, cw0, 230.0, 10.0, WHITE);
    p2.text(cx0 + 16.0, cy0 + 26.0, 12.0, true, INK, "Verteilung");
    if st.visits[0] + st.visits[1] > 0 {
        p2.text(
            cx0 + 16.0,
            cy0 + 222.0,
            8.0,
            false,
            MUTED,
            &format!(
                "Dazu Tagesbesuche ohne Übernachtung: {} {} · {} {} (nicht in den Prozenten)",
                plan.name(P::A),
                st.visits[0],
                plan.name(P::B),
                st.visits[1]
            ),
        );
    }
    let rows: [(&str, [u32; 2]); 4] = [
        ("Gesamtjahr", st.total),
        ("Schulzeit", st.school),
        ("Ferien", st.holiday),
        ("Wochenenden (Fr/Sa-Nächte)", st.weekend),
    ];
    for (i, (label, v)) in rows.iter().enumerate() {
        let y = cy0 + 54.0 + i as f32 * 42.0;
        p2.text(cx0 + 16.0, y, 9.0, false, MUTED, label);
        let bw = cw0 - 32.0;
        let pa = Stats::pct(*v, P::A) / 100.0;
        p2.rect(cx0 + 16.0, y + 6.0, bw, 14.0, 7.0, LINE);
        if pa > 0.0 {
            p2.rect(cx0 + 16.0, y + 6.0, (bw * pa).max(14.0), 14.0, 7.0, ca);
        }
        if pa < 1.0 {
            let wb = (bw * (1.0 - pa)).max(14.0);
            p2.rect(cx0 + 16.0 + bw - wb, y + 6.0, wb, 14.0, 7.0, cb);
        }
        p2.text_r(
            cx0 + cw0 - 16.0,
            y,
            9.0,
            true,
            INK,
            &format!(
                "{} {:.0} % ({})  ·  {} {:.0} % ({})",
                plan.name(P::A),
                pa * 100.0,
                v[0],
                plan.name(P::B),
                Stats::pct(*v, P::B),
                v[1]
            ),
        );
    }

    // Karte: Monate
    let (mx0, my0, mw0) = (428.0, 84.0, W - 428.0 - 32.0);
    p2.rect(mx0, my0, mw0, 230.0, 10.0, WHITE);
    p2.text(mx0 + 16.0, my0 + 26.0, 12.0, true, INK, "Tage pro Monat");
    let bw = (mw0 - 32.0) / 12.0;
    for m in 0..12 {
        let v = st.months[m];
        let tot = (v[0] + v[1]).max(1) as f32;
        let x = mx0 + 16.0 + bw * m as f32;
        let full = 150.0;
        let ha = full * v[0] as f32 / tot;
        p2.rect(x + 6.0, my0 + 44.0, bw - 12.0, full - ha, 3.0, cb);
        p2.rect(x + 6.0, my0 + 44.0 + full - ha, bw - 12.0, ha, 3.0, ca);
        p2.text_c(x + bw / 2.0, my0 + 208.0, 7.5, false, MUTED, &MONTHS[m].chars().take(3).collect::<String>());
        p2.text_c(x + bw / 2.0, my0 + 219.0, 7.0, true, INK, &format!("{}/{}", v[0], v[1]));
    }

    // Karte: Ferien
    let (fx0, fy0) = (32.0, 330.0);
    p2.rect(fx0, fy0, 380.0, 236.0, 10.0, WHITE);
    p2.text(fx0 + 16.0, fy0 + 26.0, 12.0, true, INK, &format!("Ferien {}", plan.bundesland.name()));
    let mut y = fy0 + 46.0;
    for per in plan.ferien().iter().filter(|p| p.start.year() == year || p.end.year() == year) {
        if y > fy0 + 226.0 {
            break;
        }
        let a = days.iter().filter(|d| per.contains(d.date) && d.who == P::A).count();
        let b = days.iter().filter(|d| per.contains(d.date) && d.who == P::B).count();
        let rule = plan.holiday_rules[per.cat.idx()];
        p2.text(fx0 + 16.0, y, 8.5, true, INK, per.cat.name());
        p2.text(
            fx0 + 110.0,
            y,
            8.5,
            false,
            MUTED,
            &format!("{} – {}", per.start.format("%d.%m.%Y"), per.end.format("%d.%m.%Y")),
        );
        p2.text_r(
            fx0 + 364.0,
            y,
            8.5,
            false,
            INK,
            &format!("{} · {} {} / {} {}", rule.mode.name(), plan.name(P::A), a, plan.name(P::B), b),
        );
        y += 14.0;
    }

    // Karte: Termine & Geburtstage
    let (tx0, ty0, tw0) = (428.0, 330.0, W - 428.0 - 32.0);
    p2.rect(tx0, ty0, tw0, 236.0, 10.0, WHITE);
    p2.text(tx0 + 16.0, ty0 + 26.0, 12.0, true, INK, "Geburtstage & feste Termine");
    let mut y = ty0 + 46.0;
    let mut lines: Vec<(Rgb, String)> = Vec::new();
    for c in &plan.children {
        let bd = NaiveDate::from_ymd_opt(year, c.birthday.month(), c.birthday.day()).unwrap_or(c.birthday);
        let who = days.iter().find(|d| d.date == bd).map(|d| d.who).unwrap_or(P::A);
        lines.push((col(who), format!("{}: Geburtstag am {} – bei {}", c.name, bd.format("%d.%m."), plan.name(who))));
    }
    for p in [P::A, P::B] {
        if let Some(b) = plan.parents[p.idx()].birthday {
            lines.push((col(p), format!("{}: Geburtstag am {}", plan.name(p), b.format("%d.%m."))));
        }
    }
    for a in &plan.appointments {
        let what = match a.kind {
            model::AptKind::Busy => "verhindert",
            model::AptKind::WithKids => "mit Kindern",
        };
        let when = if a.repeat == model::Repeat::Once {
            format!("{} – {}", a.start.format("%d.%m.%Y"), a.end.format("%d.%m.%Y"))
        } else {
            format!("{} ab {} bis {}", a.repeat.name(), a.start.format("%d.%m."), a.until.format("%d.%m.%Y"))
        };
        lines.push((col(a.parent), format!("{} ({}, {}): {}", a.title, plan.name(a.parent), what, when)));
    }
    for di in days.iter().filter(|d| d.visit.is_some()) {
        let v = di.visit.unwrap();
        lines.push((col(v.who), format!("Tagsüber bei {} am {} ({}, ohne Übernachtung)", plan.name(v.who), di.date.format("%d.%m."), v.time_text())));
    }
    for (d, (h, m)) in plan.handover_times.iter().filter(|(d, _)| d.year() == year) {
        if let Some(di) = days.iter().find(|x| x.date == *d) {
            if di.handover_from.is_some() {
                lines.push((col(di.who), format!("Übergabe am {} um {h:02}:{m:02} Uhr (statt {})", d.format("%d.%m."), plan.handover())));
            }
        }
    }
    for (c, l) in lines {
        if y > ty0 + 226.0 {
            break;
        }
        p2.circle(tx0 + 20.0, y - 3.0, 3.0, c);
        p2.text(tx0 + 30.0, y, 8.5, false, INK, &l);
        y += 14.0;
    }
    let ft: Vec<String> = holidays::feiertage(plan.bundesland, year)
        .iter()
        .map(|(d, n)| format!("{} {}", d.format("%d.%m."), n))
        .collect();
    let _ = ft;

    build_pdf(&[p1.c, p2.c])
}

fn build_pdf(pages: &[String]) -> Vec<u8> {
    let mut objs: Vec<Vec<u8>> = Vec::new();
    let n = pages.len();
    // 1 Katalog, 2 Seiten, 3 F1, 4 F2, dann je Seite: Seite + Inhalt
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + i * 2)).collect();
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), n).into_bytes());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
    for (i, c) in pages.iter().enumerate() {
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W:.2} {H:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                6 + i * 2
            )
            .into_bytes(),
        );
        let bytes = latin1(c);
        let mut o = format!("<< /Length {} >>\nstream\n", bytes.len()).into_bytes();
        o.extend_from_slice(&bytes);
        o.extend_from_slice(b"\nendstream");
        objs.push(o);
    }
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {} /Root 1 0 R /Info << /Title (Kinder Kalender) /Producer (Kinder Kalender) >> >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1)
            .as_bytes(),
    );
    out
}

/// Inhaltsströme enthalten nur ASCII (Sonderzeichen sind oktal kodiert).
fn latin1(s: &str) -> Vec<u8> {
    s.chars().map(|c| if (c as u32) < 128 { c as u8 } else { b'?' }).collect()
}

#[allow(dead_code)]
pub fn ferien_label(c: Option<Category>) -> &'static str {
    c.map(|c| c.name()).unwrap_or("")
}

#[allow(dead_code)]
pub fn next_day(d: NaiveDate) -> NaiveDate {
    d + Duration::days(1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_pdf_and_ics() {
        let mut plan = crate::model::Plan::default();
        // eigene Übergabezeit am 10.1. (Übergabetag) – muss im iCal-Eintrag erscheinen
        plan.handover_times.insert(crate::model::d(2027, 1, 10), (8, 30));
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shots");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("test.pdf"), super::pdf(&plan, 2027)).unwrap();
        let days = plan.compute(crate::model::d(2027, 1, 1), crate::model::d(2027, 12, 31));
        let ics = super::ical(&plan, &days, None);
        assert!(ics.contains("SUMMARY:Kids bei Mama"));
        assert!(ics.contains("20270110T083000"), "eigene Übergabezeit fehlt im Kalender");
        std::fs::write(dir.join("test.ics"), ics).unwrap();
    }
}
