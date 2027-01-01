use eframe::egui::{Align2, Rect, Ui, pos2, vec2};

use super::{
    FELD, GELB, GRUEN, Knopf, Linie, OCKER, ROT, TINTE, TINTE_BLASS, analyse, diagramm, einheit,
    feld, fuss_abtrennen, hochkant, knopfreihe, kopf, rund, schrift,
};
use crate::app::{Taste, korrigierbar};
use crate::spiel::{Partie, Teil, zeit_text};
use crate::statistik::Auswertung;

pub fn zeichnen(ui: &Ui, aus: &mut Vec<Taste>, partie: &Partie, loeschen: bool) {
    let p = ui.painter();
    let u = einheit(p);
    let a = Auswertung::neu(partie);
    let links = crate::speicher::austausch::datum(partie.beginn);
    let mut r = kopf(p, &format!("{} · {links}", partie.modus.name()), &partie.titel());

    let hinweis = if partie.teil == Teil::Eins {
        Some("Übergabe: Punkte und Minus am zweiten Tisch eingeben".to_owned())
    } else {
        crate::bericht::hinweis(partie)
    };
    if let Some(text) = hinweis {
        let b = Rect::from_min_size(r.min, vec2(r.width(), u * 5.5));
        p.rect_filled(b, rund(p), GELB);
        schrift(
            p,
            b.center(),
            Align2::CENTER_CENTER,
            &text,
            u * 3.8,
            b.width() * 0.96,
            TINTE,
            true,
        );
        r.min.y = b.bottom() + u * 1.5;
    }
    let tasten = knoepfe(partie, loeschen);
    let (r, fuss) = fuss_abtrennen(p, r, tasten.len());
    knopfreihe(ui, aus, fuss, &tasten);

    // Ergebnisfelder: quer eine Reihe, hochkant zwei
    let hoch = hochkant(p);
    let luecke = u * 2.0;
    let h = r.height() * if hoch { 0.34 } else { 0.36 };
    let halbzeit = partie.halbzeit().map_or("–".into(), |h| h.to_string());
    let minus = partie.minus_summe();
    let (eins, erg) = (partie.teil == Teil::Eins, partie.ergebnis());
    let felder = [
        (0.23, halbzeit, "Halbzeit", TINTE),
        (
            0.33,
            erg.to_string(),
            if eins { "Punkte Tisch 1" } else { "Ergebnis" },
            if erg < 0 { ROT } else { TINTE },
        ),
        (0.19, minus.to_string(), "Minus", if minus > 0 { ROT } else { TINTE }),
        (0.25, zeit_text(partie.dauer_ms), "Spielzeit", TINTE),
    ];
    let nutz = r.width() - 3.0 * luecke;
    let mut x = r.left();
    for (i, (anteil, text, name, farbe)) in felder.into_iter().enumerate() {
        let ort = if hoch {
            let g = vec2((r.width() - luecke) / 2.0, (h - u) / 2.0);
            let o = vec2((g.x + luecke) * (i % 2) as f32, (g.y + u) * (i / 2) as f32);
            Rect::from_min_size(r.min + o, g)
        } else {
            let b = nutz * anteil;
            x += b + luecke;
            Rect::from_min_size(pos2(x - b - luecke, r.top()), vec2(b, h))
        };
        feld(p, ort, &text, name, farbe);
    }

    // Spielanalyse
    let reihe = Rect::from_min_size(
        pos2(r.left(), r.top() + h + u * 1.5),
        vec2(r.width(), r.height() * if hoch { 0.12 } else { 0.18 }),
    );
    analyse(p, reihe, &a.spalten());

    // Verlauf und Kennzahlen
    let unten = Rect::from_min_max(pos2(r.left(), reihe.bottom() + u * 1.5), r.max);
    let (bild, tab) = if hoch {
        let y = unten.top() + unten.height() * 0.48;
        (
            Rect::from_min_max(unten.min, pos2(unten.right(), y - u)),
            Rect::from_min_max(pos2(unten.left(), y + u), unten.max),
        )
    } else {
        let x = unten.left() + unten.width() * 0.54;
        (
            Rect::from_min_max(unten.min, pos2(x, unten.bottom())),
            Rect::from_min_max(pos2(x + luecke, unten.top()), unten.max),
        )
    };
    let ab = partie.versatz() + 1;
    let linie = |werte: Vec<i32>, ab_stoss: usize| -> Vec<(f32, f32)> {
        let nummeriert = werte.into_iter().enumerate().map(|(i, w)| (ab + i, w));
        nummeriert.filter(|(n, _)| *n >= ab_stoss).map(|(n, w)| (n as f32, w as f32)).collect()
    };
    let linien = [
        Linie {
            punkte: linie(partie.verlauf(), 0),
            farbe: GRUEN,
            name: "Punktestand",
            marken: false,
        },
        // Die ersten Prognosen springen stark und würden die Skala verzerren.
        Linie {
            punkte: linie(partie.prognosen(), 10),
            farbe: OCKER,
            name: "Prognose ab Stoß 10",
            marken: false,
        },
    ];
    diagramm(p, bild, &linien, true);

    p.rect_filled(tab, rund(p), FELD);
    let werte = a.kennzahlen();
    let zh = tab.height() / (werte.len() as f32 + 0.4);
    for (i, (name, wert)) in werte.iter().enumerate() {
        let y = tab.top() + zh * (i as f32 + 0.7);
        let g = (zh * 0.72).min(u * 4.2);
        let (l, re) = (pos2(tab.left() + u * 2.0, y), pos2(tab.right() - u * 2.0, y));
        schrift(p, l, Align2::LEFT_CENTER, name, g, tab.width() * 0.62, TINTE_BLASS, false);
        schrift(p, re, Align2::RIGHT_CENTER, wert, g, tab.width() * 0.32, TINTE, true);
    }
}

fn knoepfe(partie: &Partie, loeschen: bool) -> Vec<Knopf<'static>> {
    if loeschen {
        vec![
            ("1", Taste::Ziffer(1), "Ja, endgültig löschen", true),
            ("0", Taste::Ziffer(0), "Nein, behalten", true),
        ]
    } else {
        vec![
            ("1", Taste::Ziffer(1), "Drucken", true),
            ("2", Taste::Ziffer(2), "Bearbeiten", korrigierbar(partie)),
            ("3", Taste::Ziffer(3), "Löschen", true),
            ("Enter", Taste::Enter, "Fertig", true),
        ]
    }
}
