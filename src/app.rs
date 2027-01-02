//! Ablaufsteuerung: Jede Eingabe (Num-Block oder Mausklick) ist eine `Taste`.

use chrono::Timelike as _;
use eframe::egui;

use crate::einstellungen::{Einstellungen, Tastenfeld};
use crate::plattform::{self, Postfach};
use crate::speicher::{Speicher, austausch};
use crate::spiel::{Modus, Partie, Status, Teil, Uebertrag};
use crate::statistik::{self, SpielerStatistik};
use crate::ton::Ton;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taste {
    Ziffer(u8),
    Plus,
    Minus,
    Komma,
    Enter,
    /// `/`: in der laufenden Partie Korrektur, sonst wie `Menue`
    Schraeg,
    /// `*`: öffnet das Partiemenü
    Stern,
    /// Esc: Partiemenü bzw. zurück
    Menue,
    /// Angetippter Stoß, Listeneintrag oder Einstellung
    Feld(usize),
    Hoch,
    Runter,
    Links,
    Rechts,
    /// Bild auf, Pos 1 usw.: kommt vom Num-Block nur bei ausgeschaltetem NumLock
    OhneNumLock,
}

impl Taste {
    fn aus(key: egui::Key) -> Option<Self> {
        use egui::Key;
        Some(match key {
            Key::Num0 => Self::Ziffer(0),
            Key::Num1 => Self::Ziffer(1),
            Key::Num2 => Self::Ziffer(2),
            Key::Num3 => Self::Ziffer(3),
            Key::Num4 => Self::Ziffer(4),
            Key::Num5 => Self::Ziffer(5),
            Key::Num6 => Self::Ziffer(6),
            Key::Num7 => Self::Ziffer(7),
            Key::Num8 => Self::Ziffer(8),
            Key::Num9 => Self::Ziffer(9),
            Key::Plus => Self::Plus,
            Key::Minus => Self::Minus,
            Key::Comma | Key::Period | Key::Delete | Key::Backspace => Self::Komma,
            Key::Enter => Self::Enter,
            Key::Slash => Self::Schraeg,
            Key::Escape => Self::Menue,
            Key::ArrowUp => Self::Hoch,
            Key::ArrowDown => Self::Runter,
            Key::ArrowLeft => Self::Links,
            Key::ArrowRight => Self::Rechts,
            Key::Home | Key::End | Key::PageUp | Key::PageDown | Key::Insert => Self::OhneNumLock,
            _ => return None,
        })
    }

    /// 2/4/6/8 wirken in Listen und Tabellen wie Pfeiltasten.
    fn richtung(self) -> Self {
        match self {
            Self::Ziffer(8) => Self::Hoch,
            Self::Ziffer(2) => Self::Runter,
            Self::Ziffer(4) => Self::Links,
            Self::Ziffer(6) => Self::Rechts,
            t => t,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frage {
    Vorzeitig,
    Aufgabe,
    Verwerfen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Kein,
    Menue,
    Frage(Frage),
    Korrektur { feld: usize, aendern: bool },
}

#[derive(Clone, Debug)]
pub struct Spiel {
    pub partie: Partie,
    pub laeuft: bool,
    /// Vorzeichen für die nächste Ziffer
    pub minus: bool,
    pub overlay: Overlay,
    pub numlock_hinweis: bool,
    /// Zeitpunkt der letzten Eingabe, ab dem der Stoß blinkt
    pub blinkt_seit: Option<f64>,
}

impl Spiel {
    fn neu(partie: Partie) -> Self {
        Self {
            partie,
            laeuft: false,
            minus: false,
            overlay: Overlay::Kein,
            numlock_hinweis: false,
            blinkt_seit: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SpielerListe {
    pub name: String,
    pub verein: String,
    pub modus: Modus,
    pub auswahl: usize,
}

#[derive(Clone, Debug)]
pub enum Ansicht {
    Start,
    TischWahl,
    SpielerWahl { modus: Modus, teil: Teil, seite: usize },
    NeuerSpieler { modus: Modus, teil: Teil, name: String, verein: String, feld: usize },
    Uebertrag { name: String, verein: String, eingabe: [String; 2], feld: usize },
    Spiel(Spiel),
    Ergebnis { id: String, zurueck: Option<SpielerListe>, loeschen: bool },
    Rangliste { modus: Modus, auswahl: usize },
    Spieler(SpielerListe),
    Einstellungen { feld: usize, vorschau_seit: Option<f64> },
}

pub struct App {
    db: Box<dyn Speicher>,
    pub partien: Vec<Partie>,
    pub einstellungen: Einstellungen,
    pub ansicht: Ansicht,
    /// Text und ob es ein Fehler ist; verschwindet mit der nächsten Eingabe
    pub meldung: Option<(String, bool)>,
    /// Bleibt stehen: Partien gehen beim Beenden verloren
    pub db_fehler: Option<String>,
    postfach: Postfach,
    vollbild: bool,
    #[cfg(not(target_arch = "wasm32"))]
    waechter: crate::vollbild::Waechter,
    touch: bool,
    letzte_zeit: f64,
    /// Seit wann das Startmenü zu sehen ist
    start_seit: Option<f64>,
    maus: crate::maus::Maus,
    /// Beim nächsten Bild abzuspielen
    ton: Ton,
    /// Welcher Stoß im Startmenü gezeigt wird
    pub szene: usize,
    rest_ms: f64,
}

pub const JE_SEITE: usize = 9;

fn jetzt() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl App {
    pub fn neu(db: Box<dyn Speicher>, db_fehler: Option<String>, vollbild: bool) -> Self {
        let mut app = Self {
            db,
            partien: Vec::new(),
            einstellungen: Einstellungen::default(),
            ansicht: Ansicht::Start,
            meldung: None,
            db_fehler,
            postfach: Postfach::default(),
            vollbild,
            #[cfg(not(target_arch = "wasm32"))]
            waechter: Default::default(),
            touch: plattform::touchgeraet(),
            letzte_zeit: 0.0,
            start_seit: None,
            maus: Default::default(),
            ton: Ton::Aus,
            szene: 0,
            rest_ms: 0.0,
        };
        app.neu_laden();
        match app.db.einstellungen() {
            Ok(e) => app.einstellungen = e.begrenzt(),
            Err(e) => app.meldung = Some((e, true)),
        }
        app
    }

    pub fn tastenfeld_sichtbar(&self) -> bool {
        match self.einstellungen.tastenfeld {
            Tastenfeld::Auto => self.touch,
            Tastenfeld::An => true,
            Tastenfeld::Aus => false,
        }
    }

    pub fn eingabe_gesperrt(&self, s: &Spiel) -> bool {
        self.einstellungen.blinkt(s.blinkt_seit, self.letzte_zeit)
    }

    fn neu_laden(&mut self) {
        match self.db.alle() {
            Ok(p) => self.partien = p,
            Err(e) => self.meldung = Some((e, true)),
        }
    }

    /// Meldet einen Fehler und gibt zurück, ob es geklappt hat.
    fn melden(&mut self, r: Result<(), String>) -> bool {
        match r {
            Ok(()) => true,
            Err(e) => {
                self.meldung = Some((e, true));
                false
            }
        }
    }

    /// Zuletzt begonnene, noch nicht abgeschlossene Partie.
    pub fn offene(&self) -> Option<&Partie> {
        self.partien.iter().filter(|p| p.status == Status::Offen).max_by_key(|p| p.beginn)
    }

    pub fn partie(&self, id: &str) -> Option<&Partie> {
        self.partien.iter().find(|p| p.id == id || p.quellen.iter().any(|q| q == id))
    }

    pub fn rangliste(&self, modus: Modus) -> Vec<SpielerStatistik> {
        statistik::rangliste(&self.partien, modus)
    }

    /// Partien eines Spielers, neueste zuerst; einzelne erste Hälften sind dabei.
    pub fn partien_von(&self, l: &SpielerListe) -> Vec<&Partie> {
        let mut v: Vec<_> = self
            .partien
            .iter()
            .filter(|p| {
                p.modus == l.modus
                    && p.status != Status::Offen
                    && p.name.to_lowercase() == l.name.to_lowercase()
                    && p.verein.to_lowercase() == l.verein.to_lowercase()
            })
            .collect();
        v.sort_by_key(|p| std::cmp::Reverse(p.beginn));
        v
    }

    pub fn taste(&mut self, t: Taste, ctx: &egui::Context) {
        self.meldung = None;
        let zaehlt = matches!(&self.ansicht, Ansicht::Spiel(s) if s.overlay == Overlay::Kein);
        let t = if t == Taste::Schraeg && !zaehlt { Taste::Menue } else { t };
        let alt = std::mem::replace(&mut self.ansicht, Ansicht::Start);
        self.ansicht = match alt {
            Ansicht::Start => self.start(t, ctx),
            Ansicht::TischWahl => match t {
                Taste::Ziffer(n @ 1..=2) => Ansicht::SpielerWahl {
                    modus: Modus::ZweiMal50,
                    teil: if n == 1 { Teil::Eins } else { Teil::Zwei },
                    seite: 0,
                },
                Taste::Ziffer(0) | Taste::Menue => Ansicht::Start,
                _ => Ansicht::TischWahl,
            },
            Ansicht::SpielerWahl { modus, teil, seite } => self.spielerwahl(modus, teil, seite, t),
            Ansicht::NeuerSpieler { modus, teil, name, verein, feld } => match t {
                Taste::Menue => Ansicht::SpielerWahl { modus, teil, seite: 0 },
                Taste::Enter if name.trim().is_empty() => {
                    self.meldung = Some(("Bitte einen Namen eingeben".into(), true));
                    Ansicht::NeuerSpieler { modus, teil, name, verein, feld: 0 }
                }
                Taste::Enter if feld == 0 => {
                    Ansicht::NeuerSpieler { modus, teil, name, verein, feld: 1 }
                }
                Taste::Enter => Self::partie_beginnen(modus, teil, &name, &verein),
                _ => Ansicht::NeuerSpieler { modus, teil, name, verein, feld },
            },
            Ansicht::Uebertrag { name, verein, eingabe, feld } => {
                self.uebertrag(name, verein, eingabe, feld, t)
            }
            Ansicht::Spiel(s) => self.spiel(s, t),
            Ansicht::Ergebnis { id, zurueck, loeschen } => self.ergebnis(id, zurueck, loeschen, t),
            Ansicht::Rangliste { modus, auswahl } => self.ranglisten_taste(modus, auswahl, t, ctx),
            Ansicht::Spieler(l) => self.spieler_taste(l, t),
            Ansicht::Einstellungen { feld, vorschau_seit } => {
                self.einstellungen_taste(feld, vorschau_seit, t)
            }
        };
    }

    fn start(&mut self, t: Taste, ctx: &egui::Context) -> Ansicht {
        let wahl = |modus| Ansicht::SpielerWahl { modus, teil: Teil::Ganz, seite: 0 };
        match t {
            Taste::Ziffer(1) => wahl(Modus::Stoss100),
            Taste::Ziffer(2) => wahl(Modus::Stoss50),
            Taste::Ziffer(3) => Ansicht::TischWahl,
            Taste::Ziffer(4) => Ansicht::Rangliste { modus: Modus::Stoss100, auswahl: 0 },
            Taste::Ziffer(5) => match self.offene() {
                Some(p) => Ansicht::Spiel(Spiel::neu(p.clone())),
                None => Ansicht::Start,
            },
            Taste::Ziffer(6) => Ansicht::Einstellungen { feld: 0, vorschau_seit: None },
            Taste::Ziffer(0) if !cfg!(target_arch = "wasm32") => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                Ansicht::Start
            }
            _ => Ansicht::Start,
        }
    }

    fn spielerwahl(&mut self, modus: Modus, teil: Teil, seite: usize, t: Taste) -> Ansicht {
        let spieler = statistik::bekannte_spieler(&self.partien);
        match t {
            Taste::Ziffer(0) => Self::partie_beginnen(modus, teil, "Gast", ""),
            Taste::Ziffer(n) => match spieler.get(seite * JE_SEITE + n as usize - 1) {
                Some((name, verein)) => Self::partie_beginnen(modus, teil, name, verein),
                None => Ansicht::SpielerWahl { modus, teil, seite },
            },
            Taste::Plus => Ansicht::NeuerSpieler {
                modus,
                teil,
                name: String::new(),
                verein: String::new(),
                feld: 0,
            },
            Taste::Komma => {
                let seiten = spieler.len().div_ceil(JE_SEITE).max(1);
                Ansicht::SpielerWahl { modus, teil, seite: (seite + 1) % seiten }
            }
            Taste::Menue => Ansicht::Start,
            _ => Ansicht::SpielerWahl { modus, teil, seite },
        }
    }

    fn partie_beginnen(modus: Modus, teil: Teil, name: &str, verein: &str) -> Ansicht {
        if teil == Teil::Zwei {
            return Ansicht::Uebertrag {
                name: name.trim().into(),
                verein: verein.trim().into(),
                eingabe: Default::default(),
                feld: 0,
            };
        }
        Ansicht::Spiel(Spiel::neu(Partie::neu(name, verein, modus, teil, None, jetzt())))
    }

    fn uebertrag(
        &mut self,
        name: String,
        verein: String,
        mut eingabe: [String; 2],
        mut feld: usize,
        t: Taste,
    ) -> Ansicht {
        let text = &mut eingabe[feld];
        match t {
            Taste::Ziffer(z) if text.trim_start_matches('-').len() < 3 => {
                text.push(char::from(b'0' + z));
            }
            Taste::Minus if feld == 0 => match text.strip_prefix('-') {
                Some(rest) => *text = rest.to_owned(),
                None => text.insert(0, '-'),
            },
            Taste::Komma => {
                if text.pop().is_none() {
                    feld = 0;
                }
            }
            Taste::Hoch => feld = 0,
            Taste::Menue => return Ansicht::TischWahl,
            Taste::Enter => match (eingabe[0].parse(), eingabe[1].parse()) {
                (Err(_), _) => {
                    self.meldung = Some(("Bitte die Punkte von Tisch 1 eingeben".into(), true));
                    feld = 0;
                }
                (Ok(_), Err(_)) => {
                    if feld == 1 {
                        self.meldung =
                            Some(("Bitte das Minus von Tisch 1 eingeben (0 = keins)".into(), true));
                    }
                    feld = 1;
                }
                (Ok(_), Ok(_)) if feld == 0 => feld = 1,
                (Ok(punkte), Ok(minus)) => {
                    let u = Some(Uebertrag { punkte, minus });
                    return Ansicht::Spiel(Spiel::neu(Partie::neu(
                        &name,
                        &verein,
                        Modus::ZweiMal50,
                        Teil::Zwei,
                        u,
                        jetzt(),
                    )));
                }
            },
            _ => {}
        }
        Ansicht::Uebertrag { name, verein, eingabe, feld }
    }

    fn spiel(&mut self, mut s: Spiel, t: Taste) -> Ansicht {
        if let Taste::Feld(feld) = t {
            let erlaubt = matches!(s.overlay, Overlay::Kein | Overlay::Korrektur { .. });
            if erlaubt && feld < s.partie.stoesse.len() {
                s.minus = false;
                s.overlay = Overlay::Korrektur { feld, aendern: true };
            }
            return Ansicht::Spiel(s);
        }
        match s.overlay {
            Overlay::Kein => match t {
                // Erst nach dem Blinken zählt der nächste Stoß. Ein Minus bleibt erlaubt: Ginge es
                // verloren, würde die folgende Ziffer als Pluspunkte gebucht.
                Taste::Ziffer(_) if self.eingabe_gesperrt(&s) => {}
                Taste::Ziffer(0) if s.minus => {
                    self.meldung =
                        Some(("Ein Minusstoß zählt mindestens 1 – Ziffer 1 bis 9".into(), true));
                }
                Taste::Ziffer(z) => {
                    s.numlock_hinweis = false;
                    let wert = if s.minus { -i32::from(z) } else { i32::from(z) };
                    if s.partie.stoss(wert) {
                        s.blinkt_seit = Some(self.letzte_zeit);
                        s.laeuft = !s.partie.vollstaendig();
                        s.minus = false;
                        let p = &s.partie;
                        if p.modus == Modus::Stoss100 && p.gespielt() == p.modus.halbzeit() {
                            self.ton = self.einstellungen.halbzeit_ton;
                        }
                        let r = self.db.sichern(&s.partie);
                        self.melden(r);
                    }
                }
                Taste::Minus => s.minus = !s.minus && !s.partie.vollstaendig(),
                Taste::Plus => s.minus = false,
                // Ein vorgemerktes Minus wird zuerst verworfen, erst dann ein Stoß.
                Taste::Komma if s.minus => s.minus = false,
                Taste::Komma => {
                    if s.partie.zuruecknehmen().is_some() {
                        s.blinkt_seit = None;
                        s.laeuft = true;
                        let r = self.db.sichern(&s.partie);
                        self.melden(r);
                    }
                }
                Taste::Enter if s.partie.vollstaendig() => {
                    return self.abschliessen(s, Status::Beendet);
                }
                Taste::Enter => s.laeuft = !s.laeuft,
                Taste::Menue | Taste::Stern => s.overlay = Overlay::Menue,
                Taste::Schraeg => match s.partie.stoesse.len() {
                    0 => self.meldung = Some(("Noch kein Stoß zum Korrigieren".into(), true)),
                    n => {
                        s.minus = false;
                        s.overlay = Overlay::Korrektur { feld: n - 1, aendern: false };
                    }
                },
                _ => s.numlock_hinweis = true,
            },
            Overlay::Menue => match t {
                Taste::Ziffer(1) | Taste::Menue | Taste::Enter => s.overlay = Overlay::Kein,
                Taste::Ziffer(2) if !s.partie.stoesse.is_empty() => {
                    s.minus = false;
                    let feld = s.partie.stoesse.len() - 1;
                    s.overlay = Overlay::Korrektur { feld, aendern: false };
                }
                Taste::Ziffer(3) if !s.partie.stoesse.is_empty() => {
                    s.overlay = Overlay::Frage(Frage::Vorzeitig);
                }
                Taste::Ziffer(4) => s.overlay = Overlay::Frage(Frage::Aufgabe),
                Taste::Ziffer(5) => s.overlay = Overlay::Frage(Frage::Verwerfen),
                Taste::Ziffer(0) => {
                    if !s.partie.stoesse.is_empty() {
                        let r = self.db.sichern(&s.partie);
                        if !self.melden(r) {
                            return Ansicht::Spiel(s);
                        }
                    }
                    self.neu_laden();
                    return Ansicht::Start;
                }
                _ => {}
            },
            Overlay::Frage(frage) => match t {
                Taste::Ziffer(1) => {
                    return match frage {
                        Frage::Vorzeitig if s.partie.vollstaendig() => {
                            self.abschliessen(s, Status::Beendet)
                        }
                        Frage::Vorzeitig => self.abschliessen(s, Status::Vorzeitig),
                        Frage::Aufgabe => self.abschliessen(s, Status::Aufgabe),
                        Frage::Verwerfen => {
                            let r = self.db.loeschen(&s.partie.id);
                            if !self.melden(r) {
                                return Ansicht::Spiel(s);
                            }
                            self.neu_laden();
                            Ansicht::Start
                        }
                    };
                }
                Taste::Ziffer(0) | Taste::Menue | Taste::Komma => s.overlay = Overlay::Menue,
                _ => {}
            },
            Overlay::Korrektur { feld, aendern: false } => {
                let letztes = s.partie.stoesse.len() - 1;
                let neu = match t.richtung() {
                    Taste::Links => feld.saturating_sub(1),
                    Taste::Rechts => (feld + 1).min(letztes),
                    Taste::Hoch => feld.checked_sub(10).unwrap_or(feld),
                    Taste::Runter if feld + 10 <= letztes => feld + 10,
                    _ => feld,
                };
                s.overlay = match t {
                    Taste::Menue | Taste::Komma => Overlay::Kein,
                    _ => Overlay::Korrektur { feld: neu, aendern: t == Taste::Enter },
                };
            }
            Overlay::Korrektur { feld, aendern: true } => match t {
                Taste::Ziffer(0) if s.minus => {
                    self.meldung =
                        Some(("Ein Minusstoß zählt mindestens 1 – Ziffer 1 bis 9".into(), true));
                }
                Taste::Ziffer(z) => {
                    let wert = if s.minus { -i32::from(z) } else { i32::from(z) };
                    s.partie.korrigieren(feld, wert);
                    s.minus = false;
                    s.overlay = Overlay::Korrektur { feld, aendern: false };
                    let r = self.db.sichern(&s.partie);
                    self.melden(r);
                }
                Taste::Minus => s.minus = !s.minus,
                Taste::Plus => s.minus = false,
                Taste::Menue | Taste::Komma => {
                    s.minus = false;
                    s.overlay = Overlay::Korrektur { feld, aendern: false };
                }
                _ => {}
            },
        }
        Ansicht::Spiel(s)
    }

    fn abschliessen(&mut self, mut s: Spiel, status: Status) -> Ansicht {
        let mut fertig = s.partie.clone();
        fertig.status = status;
        let r = self.db.sichern(&fertig);
        if !self.melden(r) {
            s.overlay = Overlay::Kein;
            return Ansicht::Spiel(s);
        }
        let r = austausch::zusammenfuehren(self.db.as_mut()).map(|_| ());
        self.melden(r);
        self.neu_laden();
        Ansicht::Ergebnis { id: fertig.id, zurueck: None, loeschen: false }
    }

    fn ergebnis(
        &mut self,
        id: String,
        zurueck: Option<SpielerListe>,
        loeschen: bool,
        t: Taste,
    ) -> Ansicht {
        let Some(p) = self.partie(&id).cloned() else { return Ansicht::Start };
        let weiter =
            |zurueck: Option<SpielerListe>| zurueck.map_or(Ansicht::Start, Ansicht::Spieler);
        match t {
            Taste::Ziffer(1) if loeschen => {
                let r = self.db.loeschen(&p.id);
                if self.melden(r) {
                    self.neu_laden();
                    return weiter(zurueck);
                }
            }
            Taste::Ziffer(0) | Taste::Menue if loeschen => {}
            _ if loeschen => return Ansicht::Ergebnis { id, zurueck, loeschen },
            Taste::Ziffer(1) => {
                let name = format!("{}_{}.html", plattform::dateiname(&p.titel()), p.beginn);
                self.meldung =
                    Some(match plattform::bericht_oeffnen(&name, &crate::bericht::html(&p)) {
                        Ok(m) => (m, false),
                        Err(e) => (e, true),
                    });
            }
            Taste::Ziffer(2) if korrigierbar(&p) => {
                // Bis zum erneuten Abschluss gilt die Partie wieder als offen.
                let mut p = p;
                p.status = Status::Offen;
                let feld = p.stoesse.len() - 1;
                let mut s = Spiel::neu(p);
                s.overlay = Overlay::Korrektur { feld, aendern: false };
                return Ansicht::Spiel(s);
            }
            Taste::Ziffer(3) => return Ansicht::Ergebnis { id, zurueck, loeschen: true },
            Taste::Enter | Taste::Menue | Taste::Ziffer(0) => return weiter(zurueck),
            _ => {}
        }
        Ansicht::Ergebnis { id, zurueck, loeschen: false }
    }

    fn ranglisten_taste(
        &mut self,
        modus: Modus,
        auswahl: usize,
        t: Taste,
        ctx: &egui::Context,
    ) -> Ansicht {
        let liste = self.rangliste(modus);
        let (auswahl, t) = antippen(auswahl, t);
        match t.richtung() {
            Taste::Hoch => Ansicht::Rangliste { modus, auswahl: auswahl.saturating_sub(1) },
            Taste::Runter => {
                let max = liste.len().saturating_sub(1);
                Ansicht::Rangliste { modus, auswahl: (auswahl + 1).min(max) }
            }
            r @ (Taste::Links | Taste::Rechts) => {
                Ansicht::Rangliste { modus: naechster_modus(modus, r), auswahl: 0 }
            }
            Taste::Enter => match liste.get(auswahl) {
                Some(s) => Ansicht::Spieler(SpielerListe {
                    name: s.name.clone(),
                    verein: s.verein.clone(),
                    modus,
                    auswahl: 0,
                }),
                None => Ansicht::Rangliste { modus, auswahl },
            },
            Taste::Menue | Taste::Ziffer(0) => Ansicht::Start,
            t => {
                match t {
                    Taste::Ziffer(7) => {
                        self.exportieren("bk-scoreboard.json", austausch::als_json(&self.partien))
                    }
                    Taste::Ziffer(3) => {
                        self.exportieren(
                            "bk-scoreboard.csv",
                            Ok(austausch::als_csv(&self.partien)),
                        );
                    }
                    Taste::Ziffer(9) => plattform::datei_waehlen(&self.postfach, ctx),
                    _ => {}
                }
                Ansicht::Rangliste { modus, auswahl }
            }
        }
    }

    fn einstellungen_taste(
        &mut self,
        mut feld: usize,
        mut vorschau_seit: Option<f64>,
        t: Taste,
    ) -> Ansicht {
        let mut e = self.einstellungen;
        let vorher = feld;
        match t.richtung() {
            Taste::Hoch => feld = feld.saturating_sub(1),
            Taste::Runter => feld = (feld + 1).min(4),
            Taste::Feld(i) => feld = i.min(4),
            r @ (Taste::Links | Taste::Rechts) => {
                let mehr = r == Taste::Rechts;
                match (feld, mehr) {
                    (0, true) => e.blinken += 1,
                    (0, false) => e.blinken = e.blinken.saturating_sub(1),
                    (1, true) => e.blink_ms += Einstellungen::SCHRITT_MS,
                    (1, false) => e.blink_ms -= Einstellungen::SCHRITT_MS,
                    (3, _) => e.animation_stellen(mehr),
                    (4, _) => {
                        e.halbzeit_ton = e.halbzeit_ton.weiter(mehr);
                        self.ton = e.halbzeit_ton;
                    }
                    _ => {
                        let i = e.tastenfeld as usize + if mehr { 1 } else { 2 };
                        e.tastenfeld = Tastenfeld::ALLE[i % 3];
                    }
                }
                e = e.begrenzt();
                if e != self.einstellungen {
                    self.einstellungen = e;
                    let r = self.db.einstellungen_sichern(e);
                    self.melden(r);
                }
                vorschau_seit = Some(self.letzte_zeit);
            }
            Taste::Enter => {
                vorschau_seit = Some(self.letzte_zeit);
                match feld {
                    3 => self.andere_szene(0), // der Reihe nach
                    4 => self.ton = e.halbzeit_ton,
                    _ => {}
                }
            }
            Taste::Menue | Taste::Ziffer(0) => return Ansicht::Start,
            _ => {}
        }
        if feld != vorher {
            vorschau_seit = None;
        }
        Ansicht::Einstellungen { feld, vorschau_seit }
    }

    fn exportieren(&mut self, name: &str, inhalt: Result<String, String>) {
        self.meldung = match inhalt.and_then(|i| plattform::datei_sichern(name, &i)) {
            Ok(m) => m.map(|m| (m, false)),
            Err(e) => Some((e, true)),
        };
    }

    fn spieler_taste(&mut self, mut l: SpielerListe, taste: Taste) -> Ansicht {
        let anzahl = self.partien_von(&l).len();
        let t;
        (l.auswahl, t) = antippen(l.auswahl, taste);
        match t.richtung() {
            Taste::Hoch => l.auswahl = l.auswahl.saturating_sub(1),
            Taste::Runter => l.auswahl = (l.auswahl + 1).min(anzahl.saturating_sub(1)),
            r @ (Taste::Links | Taste::Rechts) => {
                l.modus = naechster_modus(l.modus, r);
                l.auswahl = 0;
            }
            Taste::Enter => {
                if let Some(p) = self.partien_von(&l).get(l.auswahl) {
                    let id = p.id.clone();
                    return Ansicht::Ergebnis { id, zurueck: Some(l), loeschen: false };
                }
            }
            Taste::Menue | Taste::Ziffer(0) => {
                return Ansicht::Rangliste { modus: l.modus, auswahl: 0 };
            }
            _ => {}
        }
        Ansicht::Spieler(l)
    }

    fn import_abholen(&mut self) {
        let Some(inhalt) = self.postfach.borrow_mut().take() else { return };
        let r = inhalt.and_then(|json| austausch::importieren(self.db.as_mut(), &json));
        self.meldung = Some(match r {
            Ok(b) => (
                format!(
                    "Import: {} neu, {} bereits vorhanden, {} aus zwei Hälften vereint",
                    b.neu, b.bekannt, b.zusammengefuehrt
                ),
                false,
            ),
            Err(e) => (e, true),
        });
        // Ein Ladefehler soll die Importmeldung nicht verdecken, darum erst danach.
        self.neu_laden();
    }

    /// Millisekunden, bis sich das Bild ohne Eingabe ändert. Häufiger zu zeichnen
    /// belastet Rechner ohne Grafikkarte unnötig.
    fn bis_aenderung(&self, zeit: f64, sekunde: u32) -> u64 {
        // Uhrzeit in der Kopfzeile
        let mut ms = f64::from(60 - sekunde.min(59)) * 1000.0;
        let seit = match &self.ansicht {
            Ansicht::Spiel(s) => {
                if s.laeuft && !s.partie.vollstaendig() {
                    ms = ms.min((1000 - s.partie.dauer_ms % 1000) as f64);
                }
                s.blinkt_seit
            }
            Ansicht::Einstellungen { feld, vorschau_seit } if *feld < 3 => *vorschau_seit,
            _ => None,
        };
        if let Some(beginn) = self.animation_seit(zeit).filter(|s| *s < 0.0) {
            ms = ms.min(-beginn * 1000.0);
        }
        if let Some(wechsel) = self.einstellungen.bis_wechsel(seit, zeit) {
            ms = ms.min(wechsel);
        }
        // Etwas Zugabe, damit das Bild nicht knapp vor der Änderung entsteht
        ms as u64 + 15
    }

    /// Sekunden seit Beginn der Animation im Startmenü, negativ davor. Sie läuft
    /// einmal je Besuch, damit sie weder ablenkt noch dauerhaft Rechenzeit kostet.
    pub fn animation_seit(&self, zeit: f64) -> Option<f64> {
        let warten = self.einstellungen.animation_s;
        self.start_seit.filter(|_| warten > 0).map(|ab| zeit - ab - f64::from(warten))
    }

    /// Wählt je nach `zufall` eine andere als die zuletzt gezeigte Szene.
    fn andere_szene(&mut self, zufall: usize) {
        let n = crate::kegelspiel::SZENEN.len();
        self.szene = (self.szene + 1 + zufall % (n - 1)) % n;
    }

    fn uhr(&mut self, zeit: f64) {
        let dt = (zeit - self.letzte_zeit).max(0.0) * 1000.0;
        self.letzte_zeit = zeit;
        if let Ansicht::Spiel(s) = &mut self.ansicht
            && s.laeuft
            && !s.partie.vollstaendig()
        {
            self.rest_ms += dt;
            s.partie.dauer_ms += self.rest_ms as u64;
            self.rest_ms = self.rest_ms.fract();
        }
    }
}

/// Ein angetippter Listeneintrag wird gewählt und geöffnet.
fn antippen(auswahl: usize, t: Taste) -> (usize, Taste) {
    match t {
        Taste::Feld(i) => (i, Taste::Enter),
        t => (auswahl, t),
    }
}

pub fn korrigierbar(p: &Partie) -> bool {
    p.status == Status::Beendet && p.vollstaendig() && !p.stoesse.is_empty()
}

fn naechster_modus(m: Modus, r: Taste) -> Modus {
    let i = Modus::ALLE.iter().position(|x| *x == m).unwrap_or(0);
    Modus::ALLE[(i + if r == Taste::Rechts { 1 } else { 2 }) % 3]
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (zeit, tasten, f11) = ctx.input(|i| {
            // Gehaltene Tasten (repeat) dürfen keinen zweiten Stoß buchen.
            let tasten: Vec<Taste> = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. }
                        if !modifiers.ctrl && !modifiers.alt && !modifiers.command =>
                    {
                        Taste::aus(*key)
                    }
                    // egui kennt `*` nicht als Taste. Wiederholungen schaden nicht: Stern öffnet nur.
                    egui::Event::Text(t) if t == "*" => Some(Taste::Stern),
                    _ => None,
                })
                .collect();
            (i.time, tasten, i.key_pressed(egui::Key::F11))
        });
        self.touch |= ctx.input(|i| i.any_touches());
        self.maus.beobachten(&ctx);
        self.uhr(zeit);
        self.import_abholen();
        if !matches!(self.ansicht, Ansicht::Start) {
            self.start_seit = None;
        } else if self.start_seit.is_none() {
            self.start_seit = Some(zeit);
            self.andere_szene(jetzt() as usize);
        }
        if f11 && !cfg!(target_arch = "wasm32") {
            self.vollbild = !self.vollbild;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.vollbild));
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.waechter.nachziehen(&ctx, self.vollbild);
        // egui kann ein Bild verwerfen und neu aufbauen; Eingaben zählen nur beim ersten Durchlauf.
        let tasten = if ctx.current_pass_index() == 0 { tasten } else { Vec::new() };
        for t in tasten {
            // Im Textfeld gehören alle Zeichen dem Namen.
            if matches!(self.ansicht, Ansicht::NeuerSpieler { .. })
                && !matches!(t, Taste::Enter | Taste::Menue)
            {
                continue;
            }
            self.taste(t, &ctx);
        }
        for t in crate::ansicht::zeichnen(self, ui) {
            self.taste(t, &ctx);
            ctx.request_repaint();
        }
        if let Some(wav) = std::mem::replace(&mut self.ton, Ton::Aus).wav() {
            let r = plattform::abspielen(wav);
            self.melden(r);
        }
        self.maus.zeiger_setzen(&ctx);
        let pause = self.bis_aenderung(zeit, chrono::Local::now().second());
        ctx.request_repaint_after(std::time::Duration::from_millis(pause));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speicher::sqlite::Sqlite;

    fn app() -> (App, egui::Context) {
        (App::neu(Box::new(Sqlite::im_speicher().unwrap()), None, false), egui::Context::default())
    }

    /// Spielt eine Tastenfolge ein; `/` = Korrektur, `*` = Menü, `e` = Enter, `,` = zurück.
    fn tippen(a: &mut App, ctx: &egui::Context, folge: &str) {
        for c in folge.chars() {
            let t = match c {
                '0'..='9' => Taste::Ziffer(c as u8 - b'0'),
                '-' => Taste::Minus,
                '+' => Taste::Plus,
                ',' => Taste::Komma,
                'e' => Taste::Enter,
                '*' => Taste::Stern,
                '/' => Taste::Schraeg,
                _ => panic!("unbekannte Taste {c}"),
            };
            a.letzte_zeit += 20.0; // Blinken abwarten
            a.taste(t, ctx);
        }
    }

    fn partie(a: &App) -> &Partie {
        match &a.ansicht {
            Ansicht::Spiel(s) => &s.partie,
            x => panic!("keine Partie: {x:?}"),
        }
    }

    #[test]
    fn hundert_stoss_ohne_enter() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "10");
        tippen(&mut a, &c, &"3".repeat(99));
        tippen(&mut a, &c, "-2");
        assert_eq!((partie(&a).punkte(), partie(&a).gespielt()), (295, 100));
        tippen(&mut a, &c, "9"); // überzählig
        assert_eq!(partie(&a).punkte(), 295);
        tippen(&mut a, &c, ",4e");
        assert!(matches!(a.ansicht, Ansicht::Ergebnis { .. }));
        assert_eq!(a.rangliste(Modus::Stoss100)[0].bestleistung, 301);
    }

    #[test]
    fn minus_vormerken_und_aufheben() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20-+5--4-,3-0");
        assert_eq!(partie(&a).verlauf(), [5, 9, 12]);
        assert!(a.meldung.is_some());
        tippen(&mut a, &c, "6");
        assert_eq!(partie(&a).punkte(), 6);
    }

    #[test]
    fn offene_partie_fortsetzen_und_verwerfen() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "2045");
        // „Absturz“: neue Oberfläche auf derselben Datenbank
        let db = a.db;
        let mut a = App::neu(db, None, false);
        tippen(&mut a, &c, "5");
        assert_eq!(partie(&a).verlauf(), [4, 9]);
        tippen(&mut a, &c, "*51");
        assert!(a.partien.is_empty() && a.offene().is_none());
    }

    #[test]
    fn zwei_mal_fuenfzig_mit_uebertrag() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "310");
        tippen(&mut a, &c, &"2".repeat(49));
        tippen(&mut a, &c, "-3e");
        assert_eq!(a.partien[0].teil, Teil::Eins);
        assert!(a.rangliste(Modus::ZweiMal50).is_empty());
        tippen(&mut a, &c, "e320e95e3e");
        assert_eq!((partie(&a).gespielt(), partie(&a).prognose()), (50, Some(190)));
        tippen(&mut a, &c, &"1".repeat(50));
        tippen(&mut a, &c, "e");
        // Beide Hälften liegen hier auf einem PC und werden vereint.
        assert_eq!(a.partien.len(), 1);
        assert_eq!((a.partien[0].stoesse.len(), a.partien[0].punkte()), (100, 145));
    }

    #[test]
    fn stoss_nachtraeglich_korrigieren() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20123/4e-5/");
        assert_eq!(partie(&a).verlauf(), [1, -4, -1]);
        tippen(&mut a, &c, "1");
        assert_eq!(partie(&a).punkte(), 0);
    }

    #[test]
    fn schraegstrich_korrigiert_auch_nach_dem_letzten_stoss() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20/");
        assert!(a.meldung.is_some()); // noch kein Stoß
        tippen(&mut a, &c, &"1".repeat(50));
        tippen(&mut a, &c, "/e4,e");
        assert_eq!(a.partien[0].punkte(), 53);
        // Außerhalb der Partie bleibt `/` „Zurück“.
        tippen(&mut a, &c, "/4/");
        assert!(matches!(a.ansicht, Ansicht::Start));
    }

    #[test]
    fn stern_als_textzeichen_oeffnet_das_menue() {
        use eframe::App as _;
        let (mut a, c) = app();
        crate::ansicht::einrichten(&c);
        tippen(&mut a, &c, "20");
        let mut frame = eframe::Frame::_new_kittest();
        // Zweimal hintereinander wie bei gehaltener Taste: Menü bleibt offen.
        for _ in 0..2 {
            let events = vec![egui::Event::Text("*".into())];
            let mut bild = c.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                a.ui(ui, &mut frame);
            });
            bild.textures_delta.clear();
            assert!(matches!(&a.ansicht, Ansicht::Spiel(s) if s.overlay == Overlay::Menue));
        }
    }

    #[test]
    fn eingegebener_stoss_blinkt_dreimal() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20");
        a.letzte_zeit = 10.0;
        a.taste(Taste::Ziffer(4), &c);
        let Ansicht::Spiel(s) = &a.ansicht else { panic!() };
        let bild: Vec<bool> = (0..300)
            .map(|i| a.einstellungen.sichtbar(s.blinkt_seit, 10.001 + f64::from(i) * 0.01))
            .collect();
        assert!(bild[0] && bild[299]);
        assert_eq!(bild.windows(2).filter(|w| w[0] && !w[1]).count(), 3);
        // Solange es blinkt, zählt keine Ziffer; ein Minus wird schon vorgemerkt.
        a.letzte_zeit = 12.3;
        a.taste(Taste::Ziffer(5), &c);
        a.taste(Taste::Minus, &c);
        assert_eq!(partie(&a).verlauf(), [4]);
        a.letzte_zeit = 12.5;
        a.taste(Taste::Ziffer(5), &c);
        assert_eq!(partie(&a).verlauf(), [4, -1]);
        // Zurücknehmen beendet das Blinken, der richtige Wert geht sofort.
        a.taste(Taste::Komma, &c);
        a.taste(Taste::Ziffer(3), &c);
        assert_eq!(partie(&a).verlauf(), [4, 7]);
    }

    #[test]
    fn blinken_ist_einstellbar_und_wird_gespeichert() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "666"); // Einstellungen, Anzahl 3 -> 5
        tippen(&mut a, &c, "26"); // Dauer 0,8 -> 1,0 s
        let soll = Einstellungen { blinken: 5, blink_ms: 1000, ..Default::default() };
        assert_eq!((a.einstellungen, a.db.einstellungen().unwrap()), (soll, soll));
        tippen(&mut a, &c, &"4".repeat(20));
        assert_eq!(a.einstellungen.blink_ms, Einstellungen::MIN_MS);
        tippen(&mut a, &c, &"6".repeat(20));
        assert_eq!(a.einstellungen.blink_ms, Einstellungen::MAX_MS);
        tippen(&mut a, &c, "8666666666");
        assert_eq!(a.einstellungen.blinken, Einstellungen::MAX_BLINKEN);
        // Anzahl 0: weder Blinken noch Sperre
        tippen(&mut a, &c, "44444444444/20");
        a.taste(Taste::Ziffer(4), &c);
        a.taste(Taste::Ziffer(3), &c);
        assert_eq!(partie(&a).verlauf(), [4, 7]);
    }

    #[test]
    fn angetippter_stoss_laesst_sich_sofort_aendern() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20123");
        a.taste(Taste::Feld(9), &c); // noch nicht gespielt
        assert!(matches!(&a.ansicht, Ansicht::Spiel(s) if s.overlay == Overlay::Kein));
        a.taste(Taste::Feld(0), &c);
        tippen(&mut a, &c, "-4,");
        assert_eq!(partie(&a).verlauf(), [-4, -2, 1]);
        // Hinter einem Dialog liegt die Tabelle still.
        tippen(&mut a, &c, "*");
        a.taste(Taste::Feld(0), &c);
        assert!(matches!(&a.ansicht, Ansicht::Spiel(s) if s.overlay == Overlay::Menue));
    }

    #[test]
    fn tastenfeld_folgt_geraet_und_einstellung() {
        let (mut a, c) = app();
        assert!(!a.tastenfeld_sichtbar());
        a.touch = true;
        assert!(a.tastenfeld_sichtbar());
        tippen(&mut a, &c, "622"); // Zeile Tastenfeld
        tippen(&mut a, &c, "4"); // auto -> aus
        assert!(!a.tastenfeld_sichtbar());
        a.touch = false;
        tippen(&mut a, &c, "4"); // aus -> an
        assert!(a.tastenfeld_sichtbar());
    }

    #[test]
    fn alle_ansichten_zeichnen_in_jedem_format() {
        use eframe::App as _;
        for (b, h) in [(390.0, 844.0), (844.0, 390.0), (320.0, 568.0), (1920.0, 1080.0)] {
            let (mut a, c) = app();
            crate::ansicht::einrichten(&c);
            a.einstellungen.tastenfeld = Tastenfeld::An;
            let mut frame = eframe::Frame::_new_kittest();
            let schritte = [
                "", "6", "/3", "2", "0", "98", "e12e", "1-2", "/", "e", "/", "/", "*", "3", "1",
                "e4", "4", "e", "e",
            ];
            for folge in schritte {
                tippen(&mut a, &c, folge);
                let mut bild = c.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(b, h),
                        )),
                        ..Default::default()
                    },
                    |ui| a.ui(ui, &mut frame),
                );
                bild.textures_delta.clear();
            }
            assert!(matches!(a.ansicht, Ansicht::Ergebnis { .. }), "{:?}", a.ansicht);
        }
    }

    /// Klickt mit der Maus und zeichnet dafür die nötigen Bilder.
    fn klicken(a: &mut App, c: &egui::Context, zeit: &mut f64, pos: egui::Pos2) {
        use eframe::App as _;
        let knopf = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frame = eframe::Frame::_new_kittest();
        for events in
            [vec![], vec![egui::Event::PointerMoved(pos)], vec![knopf(true)], vec![knopf(false)]]
        {
            *zeit += 0.05;
            let eingabe = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(390.0, 844.0),
                )),
                time: Some(*zeit),
                events,
                ..Default::default()
            };
            let mut bild = c.run_ui(eingabe, |ui| a.ui(ui, &mut frame));
            bild.textures_delta.clear();
        }
    }

    #[test]
    fn klick_auf_schaltflaechen_und_tastenfeld() {
        let (mut a, c) = app();
        crate::ansicht::einrichten(&c);
        a.einstellungen.tastenfeld = Tastenfeld::An;
        let mut zeit = 1.0;
        // Startmenü, zweite Schaltfläche: 50 Stoß
        klicken(&mut a, &c, &mut zeit, egui::pos2(195.0, 150.0));
        assert!(
            matches!(a.ansicht, Ansicht::SpielerWahl { modus: Modus::Stoss50, .. }),
            "{:?}",
            a.ansicht
        );
        tippen(&mut a, &c, "0");
        // Mitte des Tastenfelds: 5
        klicken(&mut a, &c, &mut zeit, egui::pos2(148.0, 634.0));
        assert_eq!(partie(&a).verlauf(), [5]);
    }

    #[test]
    fn gezeichnet_wird_nur_bei_aenderungen() {
        let (mut a, c) = app();
        assert_eq!(a.bis_aenderung(5.0, 20), 40_015);
        tippen(&mut a, &c, "203");
        // 10 Sekunden nach einem Stoß: 3-mal blinken und jede Sekunde die Uhr
        let (mut zeit, mut bilder) = (a.letzte_zeit, 0);
        let ende = zeit + 10.0;
        while zeit < ende {
            a.uhr(zeit);
            bilder += 1;
            zeit += a.bis_aenderung(zeit, 0) as f64 / 1000.0;
        }
        assert!((12..=18).contains(&bilder), "{bilder} Bilder");
        assert!(!a.einstellungen.blinkt(Some(ende - 10.0), zeit));
    }

    #[test]
    fn animation_beginnt_nach_der_wartezeit_und_ist_abschaltbar() {
        let (mut a, c) = app();
        a.start_seit = Some(100.0);
        assert_eq!(a.animation_seit(103.0), Some(-7.0));
        assert_eq!(a.bis_aenderung(103.0, 0), 7_015);
        assert_eq!(a.animation_seit(112.0), Some(2.0));
        tippen(&mut a, &c, "62224"); // vierte Zeile, von 10 auf 5 Sekunden
        assert_eq!(a.einstellungen.animation_s, 5);
        tippen(&mut a, &c, "44");
        assert_eq!(a.einstellungen.animation_s, 0);
        assert_eq!(a.animation_seit(112.0), None);
        tippen(&mut a, &c, "666666");
        assert_eq!(a.einstellungen.animation_s, 60);
        for zufall in 0..20 {
            let vorher = a.szene;
            a.andere_szene(zufall);
            assert!(a.szene != vorher && a.szene < crate::kegelspiel::SZENEN.len());
        }
    }

    #[test]
    fn halbzeitton_nur_bei_100_stoss_und_abschaltbar() {
        // Liefert die Stoßnummern, bei denen ein Ton angefordert wurde.
        let spielen = |ton: Ton, auswahl: &str, anzahl: usize| {
            let (mut a, c) = app();
            a.einstellungen.halbzeit_ton = ton;
            tippen(&mut a, &c, auswahl);
            let mut bei = Vec::new();
            for n in 1..=anzahl {
                tippen(&mut a, &c, "1");
                if std::mem::replace(&mut a.ton, Ton::Aus) != Ton::Aus {
                    bei.push(n);
                }
            }
            assert_eq!(partie(&a).stoesse.len(), anzahl);
            bei
        };
        assert_eq!(spielen(Ton::Gong, "10", 100), [50]);
        assert!(spielen(Ton::Aus, "10", 60).is_empty());
        assert!(spielen(Ton::Gong, "20", 50).is_empty());
        assert!(spielen(Ton::Gong, "310", 50).is_empty()); // 2 x 50, Tisch 1
    }

    #[test]
    fn halbzeitton_einstellen_und_testen() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "62222e");
        assert_eq!(a.ton, Ton::Gong);
        tippen(&mut a, &c, "6");
        assert_eq!((a.einstellungen.halbzeit_ton, a.ton), (Ton::Glocke, Ton::Glocke));
        tippen(&mut a, &c, "44");
        assert_eq!((a.einstellungen.halbzeit_ton, a.ton), (Ton::Aus, Ton::Aus));
        tippen(&mut a, &c, "4");
        assert_eq!(a.einstellungen.halbzeit_ton, Ton::Hupe);
    }

    #[test]
    fn aufgabe_und_vorzeitig() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "2055*41e");
        tippen(&mut a, &c, "2055*31");
        let mut e: Vec<_> = a.partien.iter().map(Partie::ergebnis).collect();
        e.sort_unstable();
        assert_eq!(e, [0, 10]);
    }

    #[test]
    fn nur_pfeiltasten_melden_numlock() {
        let (mut a, c) = app();
        tippen(&mut a, &c, "20");
        a.taste(Taste::Hoch, &c);
        assert!(matches!(&a.ansicht, Ansicht::Spiel(s) if s.numlock_hinweis));
        assert_eq!(partie(&a).gespielt(), 0);
    }

    #[test]
    fn gehaltene_taste_bucht_nur_einen_stoss() {
        use eframe::App as _;
        let (mut a, c) = app();
        crate::ansicht::einrichten(&c);
        tippen(&mut a, &c, "20");
        let key = |pressed| egui::Event::Key {
            key: egui::Key::Num4,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut frame = eframe::Frame::_new_kittest();
        // Drei Anschläge ohne Loslassen = Auto-Repeat, dann neu gedrückt.
        // Dazwischen liegen 5 s, damit nicht die Blinksperre das Ergebnis erklärt.
        let schritte = [vec![key(true)], vec![key(true), key(true)], vec![key(false), key(true)]];
        for (i, events) in schritte.into_iter().enumerate() {
            let time = Some(100.0 + 5.0 * i as f64);
            let mut bild = c.run_ui(egui::RawInput { events, time, ..Default::default() }, |ui| {
                a.ui(ui, &mut frame);
            });
            bild.textures_delta.clear();
        }
        assert_eq!(partie(&a).stoesse.len(), 2);
    }
}
