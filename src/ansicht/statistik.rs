use eframe::egui::{Align2, Color32, Painter, Rect, Ui, pos2, vec2};

use super::{
    FELD, GELB, GRUEN, KREIDE, KREIDE_BLASS, Linie, ROT, TINTE, TINTE_BLASS, analyse, diagramm,
    einheit, feld, knopf, kopf, rund, schrift,
};
use crate::app::{SpielerListe, Taste};
use crate::speicher::austausch::datum;
use crate::spiel::{Modus, Partie, Status, Teil, titel};
use crate::statistik::{SpielerStatistik, komma};

/// Spalte: relative Position, Ausrichtung, Überschrift
type Spalte = (f32, Align2, &'static str);

/// Zeichnet eine Tabelle, die der Auswahl folgt.
fn tabelle(p: &Painter, r: Rect, spalten: &[Spalte], zeilen: &[Vec<String>], auswahl: usize) {
    let u = einheit(p);
    let h = u * 6.0;
    let sichtbar = ((r.height() / h) as usize).saturating_sub(1).max(1);
    let ab = (auswahl + 1).saturating_sub(sichtbar);
    let schreiben = |y: f32, i: usize, text: &str, farbe: Color32, fett: bool| {
        let (x, anker, _) = spalten[i];
        let o = pos2(r.left() + u * 1.5 + (r.width() - u * 3.0) * x, y);
        let grenze = spalten.get(i + 1).map_or(1.0, |n| n.0);
        let breite = if anker == Align2::LEFT_CENTER { (grenze - x - 0.1).max(0.1) } else { 0.3 };
        schrift(p, o, anker, text, u * 3.9, r.width() * breite, farbe, fett);
    };
    for (i, s) in spalten.iter().enumerate() {
        schreiben(r.top() + h * 0.5, i, s.2, KREIDE_BLASS, false);
    }
    for (n, zeile) in zeilen.iter().enumerate().skip(ab).take(sichtbar) {
        let z = Rect::from_min_size(
            pos2(r.left(), r.top() + h * (n - ab + 1) as f32),
            vec2(r.width(), h - u * 0.5),
        );
        p.rect_filled(z, rund(p) * 0.6, if n == auswahl { GELB } else { FELD });
        for (i, text) in zeile.iter().enumerate() {
            schreiben(z.center().y, i, text, TINTE, i <= 1);
        }
    }
}

fn disziplinen(p: &Painter, r: Rect, modus: Modus) {
    let u = einheit(p);
    let b = r.width() / 3.0;
    for (i, m) in Modus::ALLE.into_iter().enumerate() {
        let z = Rect::from_min_size(pos2(r.left() + b * i as f32, r.top()), vec2(b, r.height()))
            .shrink2(vec2(u * 0.5, 0.0));
        let gewaehlt = m == modus;
        if gewaehlt {
            p.rect_filled(z, rund(p), GRUEN);
        }
        let farbe = if gewaehlt { KREIDE } else { KREIDE_BLASS };
        schrift(
            p,
            z.center(),
            Align2::CENTER_CENTER,
            m.name(),
            u * 4.0,
            z.width(),
            farbe,
            gewaehlt,
        );
    }
}

fn fussleiste(ui: &Ui, aus: &mut Vec<Taste>, r: Rect, tasten: &[(&str, Taste, &str)]) {
    let u = einheit(ui.painter());
    // Breite nach Textlänge, damit alle Beschriftungen gleich groß bleiben
    let gewicht = |k: &str, t: &str| (k.len() + t.chars().count()) as f32 + 4.0;
    let summe: f32 = tasten.iter().map(|(k, _, t)| gewicht(k, t)).sum();
    let nutz = r.width() - u * 1.2 * (tasten.len() as f32 - 1.0);
    let mut x = r.left();
    for (k, t, text) in tasten {
        let b = nutz * gewicht(k, text) / summe;
        knopf(
            ui,
            aus,
            Rect::from_min_size(pos2(x, r.top()), vec2(b, r.height())),
            (k, *t),
            text,
            true,
        );
        x += b + u * 1.2;
    }
}

fn aufteilen(r: Rect, u: f32) -> (Rect, Rect, Rect) {
    let oben = Rect::from_min_size(r.min, vec2(r.width(), u * 6.0));
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 6.5), r.max);
    let mitte = Rect::from_min_max(
        pos2(r.left(), oben.bottom() + u * 1.5),
        pos2(r.right(), fuss.top() - u * 1.5),
    );
    (oben, mitte, fuss)
}

pub fn rangliste(
    ui: &Ui,
    aus: &mut Vec<Taste>,
    modus: Modus,
    liste: &[SpielerStatistik],
    auswahl: usize,
) {
    let p = ui.painter();
    let u = einheit(p);
    let (oben, mitte, fuss) = aufteilen(kopf(p, "Statistik", "Rangliste"), u);
    disziplinen(p, oben, modus);
    if liste.is_empty() {
        let text = format!("Noch keine gewertete Partie über {}", modus.name());
        schrift(
            p,
            mitte.center(),
            Align2::CENTER_CENTER,
            &text,
            u * 5.0,
            mitte.width(),
            KREIDE,
            false,
        );
    } else {
        let zeilen: Vec<Vec<String>> = liste
            .iter()
            .enumerate()
            .map(|(i, s)| {
                vec![
                    format!("{}.", i + 1),
                    titel(&s.name, &s.verein),
                    s.partien.to_string(),
                    komma(s.gd, 2),
                    s.bestleistung.to_string(),
                    komma(s.minus_schnitt, 1),
                ]
            })
            .collect();
        let re = Align2::RIGHT_CENTER;
        let spalten = [
            (0.045, re, "Platz"),
            (0.07, Align2::LEFT_CENTER, "Spieler"),
            (0.6, re, "Partien"),
            (0.72, re, "GD"),
            (0.87, re, "Bestwert"),
            (1.0, re, "Ø Minus"),
        ];
        tabelle(p, mitte, &spalten, &zeilen, auswahl);
    }
    fussleiste(
        ui,
        aus,
        fuss,
        &[
            ("8", Taste::Hoch, "Auf"),
            ("2", Taste::Runter, "Ab"),
            ("6", Taste::Rechts, "Disziplin"),
            ("Enter", Taste::Enter, "Öffnen"),
            ("3", Taste::Ziffer(3), "CSV"),
            ("7", Taste::Ziffer(7), "Export"),
            ("9", Taste::Ziffer(9), "Import"),
            ("/", Taste::Menue, "Zurück"),
        ],
    );
}

pub fn spieler(
    ui: &Ui,
    aus: &mut Vec<Taste>,
    l: &SpielerListe,
    werte: Option<&SpielerStatistik>,
    partien: &[&Partie],
) {
    let p = ui.painter();
    let u = einheit(p);
    let (oben, mitte, fuss) = aufteilen(kopf(p, "Statistik", &titel(&l.name, &l.verein)), u);
    disziplinen(p, oben, l.modus);
    let links = Rect::from_min_size(mitte.min, vec2(mitte.width() * 0.44, mitte.height()));
    let rechts = Rect::from_min_max(pos2(links.right() + u * 2.5, mitte.top()), mitte.max);
    if partien.is_empty() {
        let text = format!("Keine Partie über {}", l.modus.name());
        schrift(
            p,
            mitte.center(),
            Align2::CENTER_CENTER,
            &text,
            u * 5.0,
            mitte.width(),
            KREIDE,
            false,
        );
    } else {
        let zeilen: Vec<Vec<String>> = partien
            .iter()
            .map(|q| {
                let art = match (q.status, q.teil) {
                    (Status::Aufgabe, _) => "Aufgabe",
                    (Status::Vorzeitig, _) => "vorzeitig",
                    (_, Teil::Eins) => "nur Tisch 1",
                    (_, Teil::Zwei) => "mit Übertrag",
                    _ => "",
                };
                vec![datum(q.beginn), q.ergebnis().to_string(), art.into()]
            })
            .collect();
        let spalten = [
            (0.0, Align2::LEFT_CENTER, "Partie"),
            (0.66, Align2::RIGHT_CENTER, "Ergebnis"),
            (1.0, Align2::RIGHT_CENTER, ""),
        ];
        tabelle(p, links, &spalten, &zeilen, l.auswahl);
    }
    if let Some(s) = werte {
        let b = rechts.width() / 4.0;
        let h = rechts.height() * 0.24;
        let felder = [
            (s.partien.to_string(), "Partien", TINTE),
            (komma(s.gd, 1), "GD", TINTE),
            (s.bestleistung.to_string(), "Bestleistung", TINTE),
            (komma(s.minus_schnitt, 1), "Ø Minus", if s.minus_schnitt > 0.0 { ROT } else { TINTE }),
        ];
        for (i, (text, name, farbe)) in felder.into_iter().enumerate() {
            let o = pos2(rechts.left() + b * i as f32, rechts.top());
            feld(
                p,
                Rect::from_min_size(o, vec2(b, h)).shrink2(vec2(u * 0.5, 0.0)),
                &text,
                name,
                farbe,
            );
        }
        let form = Rect::from_min_size(
            pos2(rechts.left(), rechts.top() + h + u * 1.5),
            vec2(rechts.width(), rechts.height() * 0.42),
        );
        let punkte = |f: &dyn Fn(i32) -> f32| {
            s.ergebnisse.iter().enumerate().map(|(i, e)| (i as f32 + 1.0, f(*e))).collect()
        };
        let linien = [
            Linie {
                punkte: punkte(&|_| s.gd as f32),
                farbe: TINTE_BLASS,
                name: "GD",
                marken: false,
            },
            Linie {
                punkte: punkte(&|e| e as f32),
                farbe: GRUEN,
                name: "Ergebnis je Partie",
                marken: s.ergebnisse.len() <= 40,
            },
        ];
        if s.ergebnisse.len() > 1 {
            diagramm(p, form, &linien, false);
        } else {
            p.rect_filled(form, rund(p), FELD);
            let (c, m) = (form.center(), Align2::CENTER_CENTER);
            let text = "Formkurve ab zwei gewerteten Partien";
            schrift(p, c, m, text, u * 3.8, form.width() * 0.9, TINTE_BLASS, false);
        }
        let y = form.bottom() + u * 3.2;
        let text = format!("Stoßverteilung aus {} einzeln erfassten Stößen", s.gesamt.stoesse);
        let o = pos2(rechts.left() + u, y);
        schrift(p, o, Align2::LEFT_CENTER, &text, u * 3.2, rechts.width(), KREIDE_BLASS, false);
        let reihe = Rect::from_min_max(pos2(rechts.left(), y + u * 2.5), rechts.max);
        analyse(p, reihe, &s.gesamt.spalten());
    }
    fussleiste(
        ui,
        aus,
        fuss,
        &[
            ("8", Taste::Hoch, "Auf"),
            ("2", Taste::Runter, "Ab"),
            ("6", Taste::Rechts, "Disziplin"),
            ("Enter", Taste::Enter, "Partie öffnen"),
            ("/", Taste::Menue, "Zurück"),
        ],
    );
}
