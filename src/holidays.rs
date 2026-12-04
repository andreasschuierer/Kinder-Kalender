//! Bundesländer, Schulferien (eingebaute Startwerte, im Programm änderbar) und gesetzliche Feiertage.

use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Bundesland {
    BW,
    BY,
    BE,
    BB,
    HB,
    HH,
    HE,
    MV,
    NI,
    NW,
    RP,
    SL,
    SN,
    ST,
    SH,
    TH,
}

impl Bundesland {
    pub const ALL: [Bundesland; 16] = [
        Bundesland::BW,
        Bundesland::BY,
        Bundesland::BE,
        Bundesland::BB,
        Bundesland::HB,
        Bundesland::HH,
        Bundesland::HE,
        Bundesland::MV,
        Bundesland::NI,
        Bundesland::NW,
        Bundesland::RP,
        Bundesland::SL,
        Bundesland::SN,
        Bundesland::ST,
        Bundesland::SH,
        Bundesland::TH,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Bundesland::BW => "Baden-Württemberg",
            Bundesland::BY => "Bayern",
            Bundesland::BE => "Berlin",
            Bundesland::BB => "Brandenburg",
            Bundesland::HB => "Bremen",
            Bundesland::HH => "Hamburg",
            Bundesland::HE => "Hessen",
            Bundesland::MV => "Mecklenburg-Vorpommern",
            Bundesland::NI => "Niedersachsen",
            Bundesland::NW => "Nordrhein-Westfalen",
            Bundesland::RP => "Rheinland-Pfalz",
            Bundesland::SL => "Saarland",
            Bundesland::SN => "Sachsen",
            Bundesland::ST => "Sachsen-Anhalt",
            Bundesland::SH => "Schleswig-Holstein",
            Bundesland::TH => "Thüringen",
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Bundesland::BW => "BW",
            Bundesland::BY => "BY",
            Bundesland::BE => "BE",
            Bundesland::BB => "BB",
            Bundesland::HB => "HB",
            Bundesland::HH => "HH",
            Bundesland::HE => "HE",
            Bundesland::MV => "MV",
            Bundesland::NI => "NI",
            Bundesland::NW => "NW",
            Bundesland::RP => "RP",
            Bundesland::SL => "SL",
            Bundesland::SN => "SN",
            Bundesland::ST => "ST",
            Bundesland::SH => "SH",
            Bundesland::TH => "TH",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Category {
    Winter,
    Ostern,
    Pfingsten,
    Sommer,
    Herbst,
    Weihnachten,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Winter,
        Category::Ostern,
        Category::Pfingsten,
        Category::Sommer,
        Category::Herbst,
        Category::Weihnachten,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Category::Winter => "Winterferien",
            Category::Ostern => "Osterferien",
            Category::Pfingsten => "Pfingstferien",
            Category::Sommer => "Sommerferien",
            Category::Herbst => "Herbstferien",
            Category::Weihnachten => "Weihnachtsferien",
        }
    }
    pub fn idx(self) -> usize {
        self as usize
    }
    fn from_letter(c: char) -> Option<Category> {
        Some(match c {
            'I' => Category::Winter,
            'O' => Category::Ostern,
            'P' => Category::Pfingsten,
            'S' => Category::Sommer,
            'H' => Category::Herbst,
            'W' => Category::Weihnachten,
            _ => return None,
        })
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Period {
    pub cat: Category,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl Period {
    pub fn contains(&self, d: NaiveDate) -> bool {
        d >= self.start && d <= self.end
    }
    pub fn days(&self) -> i64 {
        (self.end - self.start).num_days() + 1
    }
}

/// Schulferien 2025–2028 laut www.schulferien.org (Stand 04.12.2026),
/// Zeile: Land Kategorie Beginn-Ende (dd.mm.yy). Im Programm unter „Ferien“ änderbar.
const DATA: &str = "
BW O 14.04.25-26.04.25
BW P 10.06.25-20.06.25
BW S 31.07.25-13.09.25
BW H 27.10.25-30.10.25
BW H 31.10.25-31.10.25
BW W 22.12.25-05.01.26
BY I 03.03.25-07.03.25
BY O 14.04.25-25.04.25
BY P 10.06.25-20.06.25
BY S 01.08.25-15.09.25
BY H 03.11.25-07.11.25
BY H 19.11.25-19.11.25
BY W 22.12.25-05.01.26
BE I 03.02.25-08.02.25
BE O 14.04.25-25.04.25
BE O 02.05.25-02.05.25
BE O 30.05.25-30.05.25
BE P 10.06.25-10.06.25
BE S 24.07.25-06.09.25
BE H 20.10.25-01.11.25
BE W 22.12.25-02.01.26
BB I 03.02.25-08.02.25
BB O 14.04.25-25.04.25
BB O 02.05.25-02.05.25
BB O 30.05.25-30.05.25
BB P 10.06.25-10.06.25
BB S 24.07.25-06.09.25
BB H 20.10.25-01.11.25
BB W 22.12.25-02.01.26
HB I 03.02.25-04.02.25
HB O 07.04.25-19.04.25
HB P 30.04.25-30.04.25
HB P 02.05.25-02.05.25
HB P 30.05.25-30.05.25
HB P 10.06.25-10.06.25
HB S 03.07.25-13.08.25
HB H 13.10.25-25.10.25
HB W 22.12.25-05.01.26
HH I 31.01.25-31.01.25
HH O 10.03.25-21.03.25
HH P 02.05.25-02.05.25
HH P 26.05.25-30.05.25
HH S 24.07.25-03.09.25
HH H 20.10.25-31.10.25
HH W 17.12.25-02.01.26
HE O 07.04.25-21.04.25
HE S 07.07.25-15.08.25
HE H 06.10.25-18.10.25
HE W 22.12.25-10.01.26
MV I 03.02.25-14.02.25
MV O 14.04.25-23.04.25
MV O 30.05.25-30.05.25
MV P 06.06.25-10.06.25
MV S 28.07.25-06.09.25
MV H 02.10.25-02.10.25
MV H 20.10.25-24.10.25
MV H 03.11.25-03.11.25
MV W 20.12.25-03.01.26
NI I 03.02.25-04.02.25
NI O 07.04.25-19.04.25
NI O 30.04.25-30.04.25
NI P 02.05.25-02.05.25
NI P 30.05.25-30.05.25
NI P 10.06.25-10.06.25
NI S 03.07.25-13.08.25
NI H 13.10.25-25.10.25
NI W 22.12.25-05.01.26
NW O 14.04.25-26.04.25
NW P 10.06.25-10.06.25
NW S 14.07.25-26.08.25
NW H 13.10.25-25.10.25
NW W 22.12.25-06.01.26
RP O 14.04.25-25.04.25
RP S 07.07.25-15.08.25
RP H 13.10.25-24.10.25
RP W 22.12.25-07.01.26
SL I 24.02.25-04.03.25
SL O 14.04.25-25.04.25
SL S 07.07.25-14.08.25
SL H 13.10.25-24.10.25
SL W 22.12.25-02.01.26
SN I 17.02.25-01.03.25
SN O 18.04.25-25.04.25
SN O 30.05.25-30.05.25
SN S 28.06.25-08.08.25
SN H 06.10.25-18.10.25
SN W 22.12.25-02.01.26
ST I 27.01.25-31.01.25
ST O 07.04.25-19.04.25
ST P 30.05.25-30.05.25
ST S 28.06.25-08.08.25
ST H 13.10.25-25.10.25
ST W 22.12.25-05.01.26
SH O 11.04.25-25.04.25
SH P 30.05.25-30.05.25
SH S 28.07.25-06.09.25
SH H 20.10.25-30.10.25
SH W 19.12.25-06.01.26
TH I 03.02.25-08.02.25
TH O 07.04.25-19.04.25
TH P 30.05.25-30.05.25
TH S 28.06.25-08.08.25
TH H 06.10.25-18.10.25
TH W 22.12.25-03.01.26
BW O 30.03.26-11.04.26
BW P 26.05.26-05.06.26
BW S 30.07.26-12.09.26
BW H 26.10.26-30.10.26
BW H 31.10.26-31.10.26
BW W 23.12.26-09.01.27
BY I 16.02.26-20.02.26
BY O 30.03.26-10.04.26
BY P 26.05.26-05.06.26
BY S 03.08.26-14.09.26
BY H 02.11.26-06.11.26
BY H 18.11.26-18.11.26
BY W 24.12.26-08.01.27
BE I 02.02.26-07.02.26
BE O 30.03.26-10.04.26
BE O 15.05.26-15.05.26
BE P 26.05.26-26.05.26
BE S 09.07.26-22.08.26
BE H 19.10.26-31.10.26
BE W 23.12.26-02.01.27
BB I 02.02.26-07.02.26
BB O 30.03.26-10.04.26
BB O 15.05.26-15.05.26
BB P 26.05.26-26.05.26
BB S 09.07.26-22.08.26
BB H 19.10.26-30.10.26
BB W 23.12.26-02.01.27
HB I 02.02.26-03.02.26
HB O 23.03.26-07.04.26
HB P 15.05.26-15.05.26
HB P 26.05.26-26.05.26
HB S 02.07.26-12.08.26
HB H 12.10.26-24.10.26
HB W 23.12.26-09.01.27
HH I 30.01.26-30.01.26
HH O 02.03.26-13.03.26
HH P 11.05.26-15.05.26
HH S 09.07.26-19.08.26
HH H 19.10.26-30.10.26
HH W 21.12.26-01.01.27
HE O 30.03.26-10.04.26
HE S 29.06.26-07.08.26
HE H 05.10.26-17.10.26
HE W 23.12.26-12.01.27
MV I 09.02.26-20.02.26
MV O 30.03.26-08.04.26
MV P 15.05.26-15.05.26
MV P 22.05.26-26.05.26
MV S 13.07.26-22.08.26
MV H 15.10.26-24.10.26
MV W 21.12.26-02.01.27
NI I 02.02.26-03.02.26
NI O 23.03.26-07.04.26
NI P 15.05.26-15.05.26
NI P 26.05.26-26.05.26
NI S 02.07.26-12.08.26
NI H 12.10.26-24.10.26
NI W 23.12.26-09.01.27
NW O 30.03.26-11.04.26
NW P 26.05.26-26.05.26
NW S 20.07.26-01.09.26
NW H 17.10.26-31.10.26
NW W 23.12.26-06.01.27
RP O 30.03.26-10.04.26
RP S 29.06.26-07.08.26
RP H 05.10.26-16.10.26
RP W 23.12.26-08.01.27
SL I 16.02.26-20.02.26
SL O 07.04.26-17.04.26
SL S 29.06.26-07.08.26
SL H 05.10.26-16.10.26
SL W 21.12.26-31.12.26
SN I 09.02.26-21.02.26
SN O 03.04.26-10.04.26
SN O 15.05.26-15.05.26
SN S 04.07.26-14.08.26
SN H 12.10.26-24.10.26
SN W 23.12.26-02.01.27
ST I 31.01.26-06.02.26
ST O 30.03.26-04.04.26
ST P 26.05.26-29.05.26
ST S 04.07.26-14.08.26
ST H 19.10.26-30.10.26
ST W 21.12.26-02.01.27
SH I 02.02.26-03.02.26
SH O 26.03.26-10.04.26
SH P 15.05.26-15.05.26
SH S 04.07.26-15.08.26
SH H 12.10.26-24.10.26
SH W 21.12.26-06.01.27
TH I 16.02.26-21.02.26
TH O 07.04.26-17.04.26
TH P 15.05.26-15.05.26
TH S 04.07.26-14.08.26
TH H 12.10.26-24.10.26
TH W 23.12.26-02.01.27
BW O 25.03.27-25.03.27
BW O 30.03.27-03.04.27
BW P 18.05.27-29.05.27
BW S 29.07.27-11.09.27
BW H 02.11.27-06.11.27
BW W 23.12.27-08.01.28
BY I 08.02.27-12.02.27
BY O 22.03.27-02.04.27
BY P 18.05.27-28.05.27
BY S 02.08.27-13.09.27
BY H 02.11.27-05.11.27
BY H 17.11.27-17.11.27
BY W 24.12.27-07.01.28
BE I 01.02.27-06.02.27
BE O 22.03.27-02.04.27
BE O 07.05.27-07.05.27
BE P 18.05.27-19.05.27
BE S 01.07.27-14.08.27
BE H 11.10.27-23.10.27
BE W 22.12.27-31.12.27
BB I 01.02.27-06.02.27
BB O 22.03.27-03.04.27
BB O 07.05.27-07.05.27
BB P 18.05.27-18.05.27
BB S 01.07.27-14.08.27
BB H 11.10.27-23.10.27
BB W 23.12.27-31.12.27
HB I 01.02.27-02.02.27
HB O 22.03.27-03.04.27
HB P 07.05.27-07.05.27
HB P 18.05.27-18.05.27
HB S 08.07.27-18.08.27
HB H 18.10.27-30.10.27
HB W 23.12.27-08.01.28
HH I 29.01.27-29.01.27
HH O 01.03.27-12.03.27
HH P 07.05.27-15.05.27
HH S 01.07.27-11.08.27
HH H 11.10.27-22.10.27
HH W 20.12.27-31.12.27
HE O 22.03.27-02.04.27
HE S 28.06.27-06.08.27
HE H 04.10.27-16.10.27
HE W 23.12.27-11.01.28
MV I 08.02.27-19.02.27
MV O 24.03.27-02.04.27
MV P 07.05.27-07.05.27
MV P 14.05.27-18.05.27
MV S 05.07.27-14.08.27
MV H 14.10.27-23.10.27
MV W 22.12.27-04.01.28
NI I 01.02.27-02.02.27
NI O 22.03.27-03.04.27
NI P 07.05.27-07.05.27
NI P 18.05.27-18.05.27
NI S 08.07.27-18.08.27
NI H 16.10.27-30.10.27
NI W 23.12.27-08.01.28
NW O 22.03.27-03.04.27
NW P 18.05.27-18.05.27
NW S 19.07.27-31.08.27
NW H 23.10.27-06.11.27
NW W 24.12.27-08.01.28
RP O 22.03.27-02.04.27
RP S 28.06.27-06.08.27
RP H 04.10.27-15.10.27
RP W 23.12.27-07.01.28
SL I 08.02.27-12.02.27
SL O 30.03.27-09.04.27
SL S 28.06.27-06.08.27
SL H 04.10.27-15.10.27
SL W 20.12.27-31.12.27
SN I 08.02.27-19.02.27
SN O 26.03.27-02.04.27
SN P 07.05.27-07.05.27
SN P 15.05.27-18.05.27
SN S 10.07.27-20.08.27
SN H 11.10.27-23.10.27
SN W 23.12.27-01.01.28
ST I 01.02.27-06.02.27
ST O 22.03.27-27.03.27
ST P 15.05.27-22.05.27
ST S 10.07.27-20.08.27
ST H 18.10.27-23.10.27
ST W 20.12.27-31.12.27
SH I 01.02.27-02.02.27
SH O 30.03.27-10.04.27
SH P 07.05.27-07.05.27
SH S 03.07.27-14.08.27
SH H 11.10.27-23.10.27
SH W 23.12.27-08.01.28
TH I 01.02.27-06.02.27
TH O 22.03.27-03.04.27
TH P 07.05.27-07.05.27
TH S 10.07.27-20.08.27
TH H 09.10.27-23.10.27
TH W 23.12.27-31.12.27
BW O 13.04.28-13.04.28
BW O 18.04.28-22.04.28
BW P 06.06.28-17.06.28
BW S 27.07.28-09.09.28
BW H 30.10.28-03.11.28
BW W 23.12.28-05.01.29
BY I 28.02.28-03.03.28
BY O 10.04.28-21.04.28
BY P 06.06.28-16.06.28
BY S 31.07.28-11.09.28
BY H 30.10.28-03.11.28
BY H 22.11.28-22.11.28
BY W 23.12.28-05.01.29
BE I 31.01.28-05.02.28
BE O 10.04.28-22.04.28
BE O 26.05.28-26.05.28
BE P 01.06.28-02.06.28
BE S 01.07.28-12.08.28
BE H 02.10.28-14.10.28
BE W 22.12.28-02.01.29
BB I 31.01.28-05.02.28
BB O 10.04.28-22.04.28
BB O 26.05.28-26.05.28
BB S 29.06.28-12.08.28
BB H 02.10.28-14.10.28
BB H 30.10.28-30.10.28
BB W 22.12.28-02.01.29
HB I 31.01.28-01.02.28
HB O 10.04.28-22.04.28
HB P 26.05.28-26.05.28
HB P 06.06.28-06.06.28
HB S 20.07.28-30.08.28
HB H 02.10.28-02.10.28
HB H 23.10.28-04.11.28
HB W 27.12.28-06.01.29
HH I 28.01.28-28.01.28
HH O 06.03.28-17.03.28
HH P 22.05.28-26.05.28
HH S 03.07.28-11.08.28
HH H 02.10.28-13.10.28
HH H 30.10.28-30.10.28
HH W 18.12.28-31.12.28
HE O 03.04.28-14.04.28
HE S 03.07.28-11.08.28
HE H 09.10.28-20.10.28
HE W 27.12.28-12.01.29
MV I 05.02.28-17.02.28
MV O 12.04.28-21.04.28
MV O 26.05.28-26.05.28
MV P 02.06.28-06.06.28
MV S 26.06.28-05.08.28
MV H 02.10.28-02.10.28
MV H 23.10.28-28.10.28
MV H 30.10.28-30.10.28
MV W 22.12.28-02.01.29
NI I 31.01.28-01.02.28
NI O 10.04.28-22.04.28
NI P 26.05.28-26.05.28
NI P 06.06.28-06.06.28
NI S 20.07.28-30.08.28
NI H 02.10.28-02.10.28
NI H 23.10.28-04.11.28
NI W 27.12.28-06.01.29
NW O 10.04.28-22.04.28
NW S 10.07.28-22.08.28
NW H 23.10.28-04.11.28
NW W 21.12.28-05.01.29
RP O 10.04.28-21.04.28
RP S 03.07.28-11.08.28
RP H 09.10.28-20.10.28
RP W 21.12.28-08.01.29
SL I 21.02.28-29.02.28
SL O 12.04.28-21.04.28
SL S 03.07.28-11.08.28
SL H 09.10.28-20.10.28
SL W 20.12.28-02.01.29
SN I 14.02.28-26.02.28
SN O 14.04.28-22.04.28
SN O 26.05.28-26.05.28
SN S 22.07.28-01.09.28
SN H 23.10.28-03.11.28
SN W 23.12.28-03.01.29
ST I 07.02.28-12.02.28
ST O 10.04.28-22.04.28
ST P 03.06.28-10.06.28
ST S 22.07.28-01.09.28
ST H 02.10.28-02.10.28
ST H 30.10.28-03.11.28
ST W 21.12.28-02.01.29
SH I 31.01.28-31.01.28
SH O 03.04.28-15.04.28
SH P 26.05.28-26.05.28
SH S 24.06.28-04.08.28
SH H 02.10.28-02.10.28
SH H 16.10.28-30.10.28
SH W 21.12.28-05.01.29
TH I 07.02.28-12.02.28
TH O 03.04.28-15.04.28
TH P 26.05.28-26.05.28
TH S 22.07.28-01.09.28
TH H 23.10.28-03.11.28
TH W 23.12.28-05.01.29
";

fn parse_short(s: &str) -> Option<NaiveDate> {
    let mut it = s.split('.');
    let d: u32 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let y: i32 = it.next()?.parse().ok()?;
    NaiveDate::from_ymd_opt(2000 + y, m, d)
}

/// Eingebaute Schulferien eines Bundeslands (alle bekannten Jahre).
pub fn builtin_ferien(bl: Bundesland) -> Vec<Period> {
    let mut out = Vec::new();
    for line in DATA.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let (Some(code), Some(cat), Some(range)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        if code != bl.code() {
            continue;
        }
        let Some(cat) = cat.chars().next().and_then(Category::from_letter) else {
            continue;
        };
        let mut r = range.split('-');
        let (Some(a), Some(b)) = (r.next().and_then(parse_short), r.next().and_then(parse_short)) else {
            continue;
        };
        out.push(Period { cat, start: a, end: b });
    }
    out
}

pub fn easter_sunday(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap()
}

/// Gesetzliche Feiertage eines Jahres in einem Bundesland.
pub fn feiertage(bl: Bundesland, year: i32) -> Vec<(NaiveDate, &'static str)> {
    use Bundesland::*;
    let ymd = |m, d| NaiveDate::from_ymd_opt(year, m, d).unwrap();
    let e = easter_sunday(year);
    let mut v = vec![
        (ymd(1, 1), "Neujahr"),
        (e - Duration::days(2), "Karfreitag"),
        (e + Duration::days(1), "Ostermontag"),
        (ymd(5, 1), "Tag der Arbeit"),
        (e + Duration::days(39), "Christi Himmelfahrt"),
        (e + Duration::days(50), "Pfingstmontag"),
        (ymd(10, 3), "Tag der Deutschen Einheit"),
        (ymd(12, 25), "1. Weihnachtstag"),
        (ymd(12, 26), "2. Weihnachtstag"),
    ];
    if matches!(bl, BW | BY | ST) {
        v.push((ymd(1, 6), "Heilige Drei Könige"));
    }
    if matches!(bl, BE | MV) {
        v.push((ymd(3, 8), "Frauentag"));
    }
    if matches!(bl, BW | BY | HE | NW | RP | SL) {
        v.push((e + Duration::days(60), "Fronleichnam"));
    }
    if matches!(bl, SL) {
        v.push((ymd(8, 15), "Mariä Himmelfahrt"));
    }
    if matches!(bl, TH) {
        v.push((ymd(9, 20), "Weltkindertag"));
    }
    if matches!(bl, BB | HB | HH | MV | NI | SN | ST | SH | TH) {
        v.push((ymd(10, 31), "Reformationstag"));
    }
    if matches!(bl, BW | BY | NW | RP | SL) {
        v.push((ymd(11, 1), "Allerheiligen"));
    }
    if matches!(bl, SN) {
        // Mittwoch vor dem 23. November
        let mut d = ymd(11, 22);
        while d.weekday() != chrono::Weekday::Wed {
            d -= Duration::days(1);
        }
        v.push((d, "Buß- und Bettag"));
    }
    v.sort_by_key(|x| x.0);
    v
}

/// Muttertag: zweiter Sonntag im Mai.
pub fn muttertag(year: i32) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, 5, 1).unwrap();
    while d.weekday() != chrono::Weekday::Sun {
        d += Duration::days(1);
    }
    d + Duration::days(7)
}

/// Vatertag: Christi Himmelfahrt.
pub fn vatertag(year: i32) -> NaiveDate {
    easter_sunday(year) + Duration::days(39)
}
