//! Datenmodell, Speicherung und die Planungslogik (wer hat die Kinder an welchem Tag).

use crate::holidays::{self, Bundesland, Category, Period};
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum P {
    A,
    B,
}

impl P {
    pub fn other(self) -> P {
        match self {
            P::A => P::B,
            P::B => P::A,
        }
    }
    pub fn idx(self) -> usize {
        match self {
            P::A => 0,
            P::B => 1,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Parent {
    pub name: String,
    pub color: [u8; 3],
    pub birthday: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Child {
    pub name: String,
    pub birthday: NaiveDate,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum HolidayMode {
    /// Normales Wechselmuster läuft weiter.
    Normal,
    /// Erste Hälfte / zweite Hälfte.
    Halves,
    /// Wochenweise abwechselnd.
    Weeks,
    /// Ganze Ferien bei einem Elternteil.
    Whole,
}

impl HolidayMode {
    pub const ALL: [HolidayMode; 4] = [
        HolidayMode::Normal,
        HolidayMode::Halves,
        HolidayMode::Weeks,
        HolidayMode::Whole,
    ];
    pub fn name(self) -> &'static str {
        match self {
            HolidayMode::Normal => "Wie im Alltag",
            HolidayMode::Halves => "Hälfte / Hälfte",
            HolidayMode::Weeks => "Wochenweise wechseln",
            HolidayMode::Whole => "Komplett bei einem",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct HolidayRule {
    pub mode: HolidayMode,
    /// Wer beginnt (in geraden Jahren, wenn jährlich gewechselt wird).
    pub first: P,
    pub alternate_yearly: bool,
}

impl HolidayRule {
    pub fn first_in(&self, year: i32) -> P {
        if self.alternate_yearly && year.rem_euclid(2) == 1 {
            self.first.other()
        } else {
            self.first
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChildBdayMode {
    Alternate,
    AlwaysA,
    AlwaysB,
    Normal,
}

impl ChildBdayMode {
    pub const ALL: [ChildBdayMode; 4] = [
        ChildBdayMode::Alternate,
        ChildBdayMode::AlwaysA,
        ChildBdayMode::AlwaysB,
        ChildBdayMode::Normal,
    ];
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AptKind {
    /// Elternteil ist verhindert → Kinder beim anderen.
    Busy,
    /// Elternteil hat die Kinder (z. B. Urlaub, Familienfeier).
    WithKids,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Repeat {
    Once,
    Weekly,
    Biweekly,
}

impl Repeat {
    pub const ALL: [Repeat; 3] = [Repeat::Once, Repeat::Weekly, Repeat::Biweekly];
    pub fn name(self) -> &'static str {
        match self {
            Repeat::Once => "Einmalig",
            Repeat::Weekly => "Jede Woche",
            Repeat::Biweekly => "Alle 2 Wochen",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Appointment {
    pub parent: P,
    pub title: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub kind: AptKind,
    pub repeat: Repeat,
    pub until: NaiveDate,
}

impl Appointment {
    pub fn covers(&self, d: NaiveDate) -> bool {
        if d < self.start {
            return false;
        }
        let len = (self.end - self.start).num_days().max(0);
        match self.repeat {
            Repeat::Once => d <= self.end,
            Repeat::Weekly | Repeat::Biweekly => {
                if d > self.until.max(self.end) {
                    return false;
                }
                let step = if self.repeat == Repeat::Weekly { 7 } else { 14 };
                let off = (d - self.start).num_days().rem_euclid(step);
                off <= len
            }
        }
    }
}

/// Tagsüber bei einem Elternteil, die Nacht bleibt beim anderen.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct DayVisit {
    pub who: P,
    pub from: (u32, u32),
    pub to: (u32, u32),
}

impl DayVisit {
    pub fn time_text(&self) -> String {
        format!("{:02}:{:02}–{:02}:{:02} Uhr", self.from.0, self.from.1, self.to.0, self.to.1)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LogEntry {
    pub at: String,
    pub who: Option<P>,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Approval {
    pub hash: u64,
    pub at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Plan {
    pub parents: [Parent; 2],
    pub children: Vec<Child>,
    pub bundesland: Bundesland,
    /// Wechselmuster: ein Eintrag pro Tag (Übernachtung ab Übergabezeit), beginnt am Montag `anchor`.
    pub pattern: Vec<P>,
    pub anchor: NaiveDate,
    pub handover_h: u32,
    pub handover_m: u32,
    /// Abweichende Übergabezeit an einzelnen Tagen (Stunde, Minute).
    pub handover_times: BTreeMap<NaiveDate, (u32, u32)>,
    /// Ganze Tage beim anderen Elternteil ohne Übernachtung (Tagesbesuch).
    pub day_visits: BTreeMap<NaiveDate, DayVisit>,
    /// Januar des Folgejahres in Übersicht, PDF und Kalender-Export mitnehmen.
    pub include_next_january: bool,
    pub holiday_rules: [HolidayRule; 6],
    /// Eigene / korrigierte Ferien pro Bundesland (sonst die eingebauten Werte).
    pub custom_ferien: BTreeMap<String, Vec<Period>>,
    pub child_bday: ChildBdayMode,
    pub child_bday_first: P,
    pub parent_bday: bool,
    pub mother_father_day: bool,
    pub appointments: Vec<Appointment>,
    pub overrides: BTreeMap<NaiveDate, P>,
    pub ical_title: String,
    pub ical_all_day: bool,
    pub ical_alarm: bool,
    /// Verlauf: wer hat wann was geändert.
    pub log: Vec<LogEntry>,
    /// Zustimmung je Elternteil (Fingerabdruck des Plans zum Zeitpunkt der Zustimmung).
    pub approvals: [Option<Approval>; 2],
}

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

pub fn pattern_every_other(start: usize, len: usize) -> Vec<P> {
    let mut v = vec![P::A; 14];
    for i in 0..len.min(14) {
        v[(start + i) % 14] = P::B;
    }
    v
}

impl Default for Plan {
    fn default() -> Self {
        let year = default_year();
        Plan {
            parents: [
                Parent {
                    name: "Mama".into(),
                    color: [236, 104, 138],
                    birthday: Some(d(1988, 3, 21)),
                },
                Parent {
                    name: "Papa".into(),
                    color: [78, 124, 246],
                    birthday: Some(d(1986, 11, 7)),
                },
            ],
            children: vec![
                Child {
                    name: "Emma".into(),
                    birthday: d(2017, 5, 14),
                },
                Child {
                    name: "Paul".into(),
                    birthday: d(2020, 9, 3),
                },
            ],
            bundesland: Bundesland::BY,
            // Jedes zweite Wochenende Do–So bei Papa (Übergabe Do → zurück So)
            pattern: pattern_every_other(3, 3),
            anchor: monday_of(d(year, 1, 4)),
            handover_h: 18,
            handover_m: 0,
            handover_times: BTreeMap::new(),
            // Beispiel: Ostersonntag tagsüber beim anderen Elternteil, ohne Übernachtung
            day_visits: BTreeMap::from([(
                holidays::easter_sunday(year),
                DayVisit { who: P::B, from: (10, 0), to: (17, 0) },
            )]),
            include_next_january: true,
            holiday_rules: [
                HolidayRule { mode: HolidayMode::Normal, first: P::A, alternate_yearly: true },
                HolidayRule { mode: HolidayMode::Halves, first: P::A, alternate_yearly: true },
                HolidayRule { mode: HolidayMode::Whole, first: P::B, alternate_yearly: true },
                HolidayRule { mode: HolidayMode::Halves, first: P::B, alternate_yearly: true },
                HolidayRule { mode: HolidayMode::Whole, first: P::A, alternate_yearly: true },
                HolidayRule { mode: HolidayMode::Halves, first: P::A, alternate_yearly: true },
            ],
            custom_ferien: BTreeMap::new(),
            child_bday: ChildBdayMode::Alternate,
            child_bday_first: P::A,
            parent_bday: true,
            mother_father_day: true,
            appointments: vec![
                Appointment {
                    parent: P::B,
                    title: "Dienstreise".into(),
                    start: d(year, 3, 10),
                    end: d(year, 3, 12),
                    kind: AptKind::Busy,
                    repeat: Repeat::Once,
                    until: d(year, 3, 12),
                },
                Appointment {
                    parent: P::A,
                    title: "Spätdienst".into(),
                    start: d(year, 1, 12),
                    end: d(year, 1, 12),
                    kind: AptKind::Busy,
                    repeat: Repeat::Biweekly,
                    until: d(year, 6, 30),
                },
            ],
            overrides: BTreeMap::new(),
            ical_title: "Kids bei {name}".into(),
            ical_all_day: false,
            ical_alarm: true,
            log: Vec::new(),
            approvals: [None, None],
        }
    }
}

pub fn default_year() -> i32 {
    let today = chrono::Local::now().date_naive();
    if today.month() >= 10 { today.year() + 1 } else { today.year() }
}

pub fn monday_of(d: NaiveDate) -> NaiveDate {
    d - Duration::days(d.weekday().num_days_from_monday() as i64)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    Pattern,
    Ferien(Category),
    ChildBirthday(String),
    ParentBirthday,
    Muttertag,
    Vatertag,
    Appointment(String),
    Manual,
}

#[derive(Clone, Debug)]
pub struct DayInfo {
    pub date: NaiveDate,
    pub who: P,
    pub reason: Reason,
    pub ferien: Option<Category>,
    pub feiertag: Option<&'static str>,
    pub birthdays: Vec<String>,
    pub appointments: Vec<(P, String, AptKind)>,
    pub conflict: Option<String>,
    /// Übergabetag: bis zur Übergabezeit bei diesem Elternteil, danach bei `who`.
    pub handover_from: Option<P>,
    /// Tagesbesuch beim anderen Elternteil (ohne Übernachtung).
    pub visit: Option<DayVisit>,
}

impl Plan {
    pub fn name(&self, p: P) -> &str {
        &self.parents[p.idx()].name
    }

    pub fn ferien(&self) -> Vec<Period> {
        let mut v = self
            .custom_ferien
            .get(self.bundesland.code())
            .cloned()
            .unwrap_or_else(|| holidays::builtin_ferien(self.bundesland));
        v.sort_by_key(|p| p.start);
        v
    }

    pub fn pattern_who(&self, date: NaiveDate) -> P {
        if self.pattern.is_empty() {
            return P::A;
        }
        let n = self.pattern.len() as i64;
        let off = (date - self.anchor).num_days().rem_euclid(n);
        self.pattern[off as usize]
    }

    pub fn pattern_share_b(&self) -> f32 {
        if self.pattern.is_empty() {
            return 0.0;
        }
        self.pattern.iter().filter(|p| **p == P::B).count() as f32 / self.pattern.len() as f32
    }

    /// Ferienblöcke: gleiche Ferienart mit kurzer Lücke wird für die Aufteilung zusammengefasst.
    fn ferien_blocks(&self, ferien: &[Period]) -> Vec<Period> {
        let mut blocks: Vec<Period> = Vec::new();
        for p in ferien {
            if let Some(last) = blocks.last_mut() {
                if last.cat == p.cat && (p.start - last.end).num_days() <= 5 {
                    last.end = last.end.max(p.end);
                    continue;
                }
            }
            blocks.push(p.clone());
        }
        blocks
    }

    pub fn compute(&self, from: NaiveDate, to: NaiveDate) -> Vec<DayInfo> {
        // einen Tag davor mitrechnen, damit auch der erste Tag als Übergabetag erkannt wird
        let mut all = self.compute_raw(from - Duration::days(1), to);
        for i in 1..all.len() {
            let prev = all[i - 1].who;
            if prev != all[i].who {
                all[i].handover_from = Some(prev);
            }
        }
        all.remove(0);
        all
    }

    fn compute_raw(&self, from: NaiveDate, to: NaiveDate) -> Vec<DayInfo> {
        let ferien = self.ferien();
        let blocks = self.ferien_blocks(&ferien);
        let mut feiertage = BTreeMap::new();
        for y in from.year()..=to.year() {
            for (dd, n) in holidays::feiertage(self.bundesland, y) {
                feiertage.insert(dd, n);
            }
        }
        let mut out = Vec::new();
        let mut date = from;
        while date <= to {
            let mut who = self.pattern_who(date);
            let mut reason = Reason::Pattern;
            let fer = ferien.iter().find(|p| p.contains(date)).map(|p| p.cat);

            // Ferien
            if let Some(cat) = fer {
                let rule = self.holiday_rules[cat.idx()];
                if let Some(b) = blocks.iter().find(|b| b.contains(date)) {
                    let first = rule.first_in(b.start.year());
                    let idx = (date - b.start).num_days();
                    let len = b.days();
                    let res = match rule.mode {
                        HolidayMode::Normal => None,
                        HolidayMode::Whole => Some(first),
                        HolidayMode::Halves => {
                            Some(if idx < (len + 1) / 2 { first } else { first.other() })
                        }
                        HolidayMode::Weeks => {
                            Some(if (idx / 7) % 2 == 0 { first } else { first.other() })
                        }
                    };
                    if let Some(p) = res {
                        who = p;
                        reason = Reason::Ferien(cat);
                    }
                }
            }

            // Geburtstage der Kinder
            let mut birthdays = Vec::new();
            for c in &self.children {
                if same_day(c.birthday, date) {
                    birthdays.push(format!("{} hat Geburtstag", c.name));
                    let p = match self.child_bday {
                        ChildBdayMode::Alternate => Some(if date.year().rem_euclid(2) == 0 {
                            self.child_bday_first
                        } else {
                            self.child_bday_first.other()
                        }),
                        ChildBdayMode::AlwaysA => Some(P::A),
                        ChildBdayMode::AlwaysB => Some(P::B),
                        ChildBdayMode::Normal => None,
                    };
                    if let Some(p) = p {
                        who = p;
                        reason = Reason::ChildBirthday(c.name.clone());
                    }
                }
            }
            // Geburtstage der Eltern
            for p in [P::A, P::B] {
                if let Some(b) = self.parents[p.idx()].birthday {
                    if same_day(b, date) {
                        birthdays.push(format!("{} hat Geburtstag", self.name(p)));
                        if self.parent_bday {
                            who = p;
                            reason = Reason::ParentBirthday;
                        }
                    }
                }
            }
            if self.mother_father_day {
                if date == holidays::muttertag(date.year()) {
                    who = P::A;
                    reason = Reason::Muttertag;
                } else if date == holidays::vatertag(date.year()) {
                    who = P::B;
                    reason = Reason::Vatertag;
                }
            }

            // Feste Termine
            let mut apts = Vec::new();
            let mut busy = [false, false];
            let mut with = [false, false];
            for a in &self.appointments {
                if a.covers(date) {
                    apts.push((a.parent, a.title.clone(), a.kind));
                    match a.kind {
                        AptKind::Busy => busy[a.parent.idx()] = true,
                        AptKind::WithKids => with[a.parent.idx()] = true,
                    }
                }
            }
            let mut conflict = None;
            for p in [P::A, P::B] {
                if busy[p.idx()] && who == p {
                    who = p.other();
                    reason = Reason::Appointment(
                        apts.iter().find(|x| x.0 == p).map(|x| x.1.clone()).unwrap_or_default(),
                    );
                }
            }
            for p in [P::A, P::B] {
                if with[p.idx()] {
                    who = p;
                    reason = Reason::Appointment(
                        apts.iter()
                            .find(|x| x.0 == p && x.2 == AptKind::WithKids)
                            .map(|x| x.1.clone())
                            .unwrap_or_default(),
                    );
                }
            }
            if busy[0] && busy[1] {
                conflict = Some("Beide Eltern sind verhindert".to_string());
            } else if with[0] && with[1] {
                conflict = Some("Beide Eltern haben die Kinder eingeplant".to_string());
            } else if (with[0] && busy[0]) || (with[1] && busy[1]) {
                conflict = Some("Termin mit Kindern und Verhinderung am selben Tag".to_string());
            }

            // Manuelle Änderung gewinnt immer
            if let Some(p) = self.overrides.get(&date) {
                if busy[p.idx()] {
                    conflict = Some(format!("{} ist an diesem Tag verhindert", self.name(*p)));
                }
                who = *p;
                reason = Reason::Manual;
            }

            out.push(DayInfo {
                date,
                who,
                reason,
                ferien: fer,
                feiertag: feiertage.get(&date).copied(),
                birthdays,
                appointments: apts,
                conflict,
                handover_from: None,
                visit: self.day_visits.get(&date).copied().filter(|v| v.who != who),
            });
            date += Duration::days(1);
        }
        out
    }

    pub fn reason_text(&self, r: &Reason) -> String {
        match r {
            Reason::Pattern => "Wechselmuster".into(),
            Reason::Ferien(c) => format!("Ferienregel ({})", c.name()),
            Reason::ChildBirthday(n) => format!("Geburtstag von {n}"),
            Reason::ParentBirthday => "Geburtstag Elternteil".into(),
            Reason::Muttertag => "Muttertag".into(),
            Reason::Vatertag => "Vatertag".into(),
            Reason::Appointment(t) => format!("Fester Termin: {t}"),
            Reason::Manual => "Von Hand geändert".into(),
        }
    }

    pub fn handover(&self) -> String {
        format!("{:02}:{:02}", self.handover_h, self.handover_m)
    }

    /// Übergabezeit an einem bestimmten Tag (eigene Zeit oder Standard).
    pub fn handover_hm(&self, d: NaiveDate) -> (u32, u32) {
        self.handover_times.get(&d).copied().unwrap_or((self.handover_h, self.handover_m))
    }

    pub fn handover_at(&self, d: NaiveDate) -> String {
        let (h, m) = self.handover_hm(d);
        format!("{h:02}:{m:02}")
    }
}

fn same_day(b: NaiveDate, date: NaiveDate) -> bool {
    if b.month() == 2 && b.day() == 29 && !is_leap(date.year()) {
        return date.month() == 2 && date.day() == 28;
    }
    b.month() == date.month() && b.day() == date.day()
}

fn is_leap(y: i32) -> bool {
    NaiveDate::from_ymd_opt(y, 2, 29).is_some()
}

#[derive(Default, Clone, Debug)]
pub struct Stats {
    pub total: [u32; 2],
    pub school: [u32; 2],
    pub holiday: [u32; 2],
    pub weekend: [u32; 2],
    pub months: [[u32; 2]; 12],
    pub handovers: u32,
    pub conflicts: u32,
    /// Tagesbesuche ohne Übernachtung je Elternteil (zählen nicht zu den Nächten).
    pub visits: [u32; 2],
}

impl Stats {
    pub fn pct(v: [u32; 2], p: P) -> f32 {
        let s = (v[0] + v[1]) as f32;
        if s == 0.0 { 0.0 } else { v[p.idx()] as f32 * 100.0 / s }
    }
}

pub fn stats(days: &[DayInfo]) -> Stats {
    let mut s = Stats::default();
    let mut prev: Option<P> = None;
    for di in days {
        let i = di.who.idx();
        s.total[i] += 1;
        if di.ferien.is_some() {
            s.holiday[i] += 1;
        } else {
            s.school[i] += 1;
        }
        if matches!(di.date.weekday(), Weekday::Fri | Weekday::Sat) {
            s.weekend[i] += 1;
        }
        s.months[di.date.month0() as usize][i] += 1;
        if let Some(p) = prev {
            if p != di.who {
                s.handovers += 1;
            }
        }
        if di.conflict.is_some() {
            s.conflicts += 1;
        }
        if let Some(v) = di.visit {
            s.visits[v.who.idx()] += 1;
        }
        prev = Some(di.who);
    }
    s
}

/// Zusammenhängende Zeiträume: (erster Tag, Tag nach dem letzten, wer).
pub fn blocks(days: &[DayInfo]) -> Vec<(NaiveDate, NaiveDate, P, Vec<String>)> {
    let mut out: Vec<(NaiveDate, NaiveDate, P, Vec<String>)> = Vec::new();
    for di in days {
        let next = di.date + Duration::days(1);
        if let Some(last) = out.last_mut() {
            if last.2 == di.who && last.1 == di.date {
                last.1 = next;
                if let Some(c) = di.ferien {
                    let n = c.name().to_string();
                    if !last.3.contains(&n) {
                        last.3.push(n);
                    }
                }
                continue;
            }
        }
        let mut notes = Vec::new();
        if let Some(c) = di.ferien {
            notes.push(c.name().to_string());
        }
        out.push((di.date, next, di.who, notes));
    }
    out
}

pub fn data_file() -> std::path::PathBuf {
    let base = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    base.join("Kinder Kalender").join("plan.json")
}

pub fn load() -> Plan {
    std::fs::read_to_string(data_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(plan: &Plan) -> std::io::Result<()> {
    let f = data_file();
    if let Some(dir) = f.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(f, serde_json::to_string_pretty(plan).unwrap_or_default())
}

impl Plan {
    /// Fingerabdruck des Planinhalts (ohne Verlauf und Zustimmungen), stabil über Programmversionen.
    pub fn content_hash(&self) -> u64 {
        let mut c = self.clone();
        c.log.clear();
        c.approvals = [None, None];
        let s = serde_json::to_string(&c).unwrap_or_default();
        let mut h: u64 = 0xcbf29ce484222325;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    pub fn approved_by(&self, p: P) -> Option<&Approval> {
        self.approvals[p.idx()].as_ref().filter(|a| a.hash == self.content_hash())
    }

    pub fn both_approved(&self) -> bool {
        self.approved_by(P::A).is_some() && self.approved_by(P::B).is_some()
    }

    /// Welche Bereiche sich gegenüber `old` geändert haben (für den Verlauf).
    pub fn changed_sections(&self, old: &Plan) -> Vec<&'static str> {
        let j = |v: &dyn erased::Ser| v.json();
        let mut out = Vec::new();
        if j(&self.parents) != j(&old.parents) || j(&self.children) != j(&old.children) {
            out.push("Familie & Namen geändert");
        }
        if self.pattern != old.pattern || self.anchor != old.anchor {
            out.push("Wechselmodell geändert");
        }
        if self.handover_h != old.handover_h || self.handover_m != old.handover_m {
            out.push("Übergabezeit geändert");
        }
        if self.handover_times != old.handover_times {
            out.push("Übergabezeit an einzelnen Tagen geändert");
        }
        if self.day_visits != old.day_visits {
            out.push("Tagesbesuche geändert");
        }
        if self.bundesland != old.bundesland {
            out.push("Bundesland geändert");
        }
        if j(&self.holiday_rules) != j(&old.holiday_rules) || j(&self.custom_ferien) != j(&old.custom_ferien) {
            out.push("Ferienregeln geändert");
        }
        if j(&self.appointments) != j(&old.appointments) {
            out.push("Feste Termine geändert");
        }
        if self.overrides != old.overrides {
            out.push("Einzelne Tage geändert");
        }
        if self.child_bday != old.child_bday
            || self.child_bday_first != old.child_bday_first
            || self.parent_bday != old.parent_bday
            || self.mother_father_day != old.mother_father_day
        {
            out.push("Geburtstagsregeln geändert");
        }
        out
    }

    pub fn add_log(&mut self, who: Option<P>, text: &str) {
        let now = chrono::Local::now();
        let at = now.format("%d.%m.%Y %H:%M").to_string();
        if let Some(last) = self.log.last_mut() {
            // gleiche Änderung derselben Person innerhalb kurzer Zeit zusammenfassen
            if last.who == who && last.text == text {
                if let Ok(t) = chrono::NaiveDateTime::parse_from_str(&last.at, "%d.%m.%Y %H:%M") {
                    if (now.naive_local() - t).num_minutes() < 15 {
                        last.at = at;
                        return;
                    }
                }
            }
        }
        self.log.push(LogEntry { at, who, text: text.to_string() });
        if self.log.len() > 300 {
            let n = self.log.len() - 300;
            self.log.drain(0..n);
        }
    }
}

mod erased {
    pub trait Ser {
        fn json(&self) -> String;
    }
    impl<T: serde::Serialize> Ser for T {
        fn json(&self) -> String {
            serde_json::to_string(self).unwrap_or_default()
        }
    }
}

/// Einstellungen nur für diesen Computer (werden nicht geteilt).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Local {
    pub me: Option<P>,
    pub shared_path: Option<std::path::PathBuf>,
}

fn local_file() -> std::path::PathBuf {
    data_file().with_file_name("dieser-computer.json")
}

pub fn load_local() -> Local {
    std::fs::read_to_string(local_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_local(l: &Local) {
    let f = local_file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(f, serde_json::to_string_pretty(l).unwrap_or_default());
}

pub fn load_from(path: &std::path::Path) -> Result<Plan, String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|_| "Die Datei ist kein Kinder-Kalender-Plan.".to_string())
}

pub fn save_to(plan: &Plan, path: &std::path::Path) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // erst in eine Hilfsdatei schreiben, dann umbenennen – so liest die andere Seite nie eine halbe Datei
    let tmp = path.with_extension("speichern");
    std::fs::write(&tmp, serde_json::to_string_pretty(plan).unwrap_or_default())?;
    std::fs::rename(tmp, path)
}

pub fn modified(path: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_basics() {
        let mut a = Plan::default();
        let h = a.content_hash();
        a.approvals[0] = Some(Approval { hash: h, at: "x".into() });
        a.add_log(Some(P::A), "Test");
        assert_eq!(a.content_hash(), h, "Verlauf/Zustimmung ändern den Fingerabdruck nicht");
        assert!(a.approved_by(P::A).is_some());
        let old = a.clone();
        a.overrides.insert(d(2027, 5, 5), P::B);
        assert!(a.approved_by(P::A).is_none(), "Zustimmung veraltet nach Änderung");
        assert_eq!(a.changed_sections(&old), vec!["Einzelne Tage geändert"]);
        let old2 = a.clone();
        a.handover_times.insert(d(2027, 1, 7), (8, 0));
        assert_eq!(a.handover_at(d(2027, 1, 7)), "08:00");
        assert_eq!(a.handover_at(d(2027, 1, 8)), "18:00");
        assert_eq!(a.changed_sections(&old2), vec!["Übergabezeit an einzelnen Tagen geändert"]);
        // Tagesbesuch: Nacht bleibt, Besuch wird gezählt
        let day = d(2027, 2, 3);
        let night = a.compute(day, day)[0].who;
        a.day_visits.insert(day, DayVisit { who: night.other(), from: (9, 0), to: (17, 0) });
        let di = &a.compute(day, day)[0];
        assert_eq!(di.who, night);
        assert!(di.visit.is_some());
        assert_eq!(stats(&a.compute(day, day)).visits[night.other().idx()], 1);
        // ältere Dateien ohne Verlauf/Zustimmungen lassen sich laden
        let mut v: serde_json::Value = serde_json::to_value(&old).unwrap();
        v.as_object_mut().unwrap().remove("log");
        v.as_object_mut().unwrap().remove("approvals");
        let back: Plan = serde_json::from_value(v).unwrap();
        assert!(back.log.is_empty());
    }
}
