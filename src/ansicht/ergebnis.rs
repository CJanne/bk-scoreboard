use eframe::egui::{Align2, Rect, Ui, pos2, vec2};

use super::{
    FELD, GELB, GRUEN, Linie, OCKER, ROT, TINTE, TINTE_BLASS, analyse, diagramm, einheit, feld,
    knopf, kopf, rund, schrift,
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
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 7.0), r.max);
    r.max.y = fuss.top() - u * 2.0;

    // Ergebnisfelder
    let luecke = u * 2.0;
    let h = r.height() * 0.36;
    let mut x = r.left();
    let nutz = r.width() - 3.0 * luecke;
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
    for (anteil, text, name, farbe) in felder {
        let b = nutz * anteil;
        feld(p, Rect::from_min_size(pos2(x, r.top()), vec2(b, h)), &text, name, farbe);
        x += b + luecke;
    }

    // Spielanalyse
    let reihe = Rect::from_min_size(
        pos2(r.left(), r.top() + h + u * 1.5),
        vec2(r.width(), r.height() * 0.18),
    );
    analyse(p, reihe, &a.spalten());

    // Verlauf und Kennzahlen
    let unten = Rect::from_min_max(pos2(r.left(), reihe.bottom() + u * 1.5), r.max);
    let bild = Rect::from_min_size(unten.min, vec2(unten.width() * 0.54, unten.height()));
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

    let tab = Rect::from_min_max(pos2(bild.right() + luecke, unten.top()), unten.max);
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

    let tasten: &[(&str, Taste, &str, bool)] = if loeschen {
        &[
            ("1", Taste::Ziffer(1), "Ja, endgültig löschen", true),
            ("0", Taste::Ziffer(0), "Nein, behalten", true),
        ]
    } else {
        &[
            ("1", Taste::Ziffer(1), "Drucken", true),
            ("2", Taste::Ziffer(2), "Bearbeiten", korrigierbar(partie)),
            ("3", Taste::Ziffer(3), "Löschen", true),
            ("Enter", Taste::Enter, "Fertig", true),
        ]
    };
    let n = tasten.len() as f32;
    let b = (fuss.width() - luecke * (n - 1.0)) / n;
    for (i, (k, t, text, aktiv)) in tasten.iter().enumerate() {
        let o = pos2(fuss.left() + (b + luecke) * i as f32, fuss.top());
        knopf(ui, aus, Rect::from_min_size(o, vec2(b, fuss.height())), (k, *t), text, *aktiv);
    }
}
