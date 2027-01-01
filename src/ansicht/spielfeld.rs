//! Die Zähltafel. Aufteilung wie beim alten BK-Scoreboard.

use eframe::egui::{Align2, Color32, Painter, Rect, Stroke, Ui, pos2, vec2};

use super::{
    FELD, GELB, KREIDE, KREIDE_BLASS, LINIE, ROT, TINTE, TINTE_BLASS, TUCH, TUCH_DUNKEL, einheit,
    feld, knopf, kopf, rahmen, rund, schrift,
};
use crate::app::{Frage, Overlay, Spiel, Taste};
use crate::spiel::{Partie, Teil, tabellenwert, zeit_text};

fn stoss_text(wert: i32) -> String {
    if wert == 0 { "x".into() } else { wert.to_string() }
}

fn vorzeichenfarbe(wert: i32) -> Color32 {
    if wert < 0 { ROT } else { TINTE }
}

pub fn zeichnen(ui: &Ui, aus: &mut Vec<Taste>, s: &Spiel) {
    let p = ui.painter();
    let u = einheit(p);
    let partie = &s.partie;
    let modus = match partie.teil {
        Teil::Ganz => partie.modus.name().to_owned(),
        Teil::Eins => "2 x 50 · Tisch 1".to_owned(),
        Teil::Zwei => "2 x 50 · Tisch 2".to_owned(),
    };
    let r = kopf(p, &modus, &partie.titel());
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 4.0), r.max);
    let r = Rect::from_min_max(r.min, pos2(r.right(), fuss.top() - u * 1.5));
    let luecke = u * 2.5;

    let links = Rect::from_min_size(r.min, vec2(r.width() * 0.63, r.height()));
    let rechts = Rect::from_min_max(pos2(links.right() + luecke, r.top()), r.max);
    let oben_h = r.height() * 0.38;

    // Stoß und Punktestand
    let b = links.width() - luecke;
    let anzahl = Rect::from_min_size(links.min, vec2(b * 0.42, oben_h));
    let stand =
        Rect::from_min_size(pos2(anzahl.right() + luecke, links.top()), vec2(b * 0.58, oben_h));
    feld(p, anzahl, &partie.gespielt().to_string(), "Stoß-Anzahl", TINTE);
    let punkte = partie.punkte();
    feld(p, stand, &punkte.to_string(), "Punktestand", vorzeichenfarbe(punkte));

    let korrektur = match s.overlay {
        Overlay::Korrektur { feld, aendern } => Some((feld, aendern)),
        _ => None,
    };
    let tafel = Rect::from_min_max(pos2(links.left(), anzahl.bottom() + u), links.max);
    tabelle(p, tafel, partie, korrektur);

    // Rechte Spalte
    let halb = (rechts.width() - luecke) / 2.0;
    let klein = vec2(halb, r.height() * 0.19);
    let strich = |w: Option<i32>| w.map_or("–".to_owned(), |w| w.to_string());
    let prognose = partie.prognose();
    feld(
        p,
        Rect::from_min_size(rechts.min, klein),
        &strich(prognose),
        "Prognose",
        vorzeichenfarbe(prognose.unwrap_or(0)),
    );
    let halbzeit = partie.halbzeit();
    feld(
        p,
        Rect::from_min_size(pos2(rechts.left() + halb + luecke, rechts.top()), klein),
        &strich(halbzeit),
        "Halbzeit",
        vorzeichenfarbe(halbzeit.unwrap_or(0)),
    );

    let hoehe = rechts.height();
    let zeile = |von: f32, bis: f32, breite: f32| {
        Rect::from_min_max(
            pos2(rechts.center().x - rechts.width() * breite / 2.0, rechts.top() + hoehe * von),
            pos2(rechts.center().x + rechts.width() * breite / 2.0, rechts.top() + hoehe * bis),
        )
    };
    let stoss = zeile(0.225, 0.61, 0.72);
    if s.minus && korrektur.is_none() {
        feld(p, stoss, "–", "Minus: Ziffer 1 bis 9", ROT);
    } else {
        let wert = partie.stoesse.last().map(|s| s.wert);
        let sichtbar = s.stoss_sichtbar(ui.input(|i| i.time));
        let text = wert.filter(|_| sichtbar).map_or(String::new(), stoss_text);
        feld(p, stoss, &text, "Aktueller Stoß", vorzeichenfarbe(wert.unwrap_or(0)));
    }
    let minus = partie.minus_summe();
    let farbe = if minus > 0 { ROT } else { TINTE };
    feld(p, zeile(0.635, 0.82, 0.55), &minus.to_string(), "Minus", farbe);
    let pause = !s.laeuft && !partie.vollstaendig();
    let dauer = if pause { "Spieldauer – Uhr steht" } else { "Spieldauer" };
    feld(p, zeile(0.845, 1.0, 0.8), &zeit_text(partie.dauer_ms), dauer, TINTE);

    fusszeile(p, fuss, s);
    match s.overlay {
        Overlay::Menue => menue(ui, aus, s),
        Overlay::Frage(f) => frage(ui, aus, f, partie),
        _ => {}
    }
}

fn tabelle(p: &Painter, r: Rect, partie: &Partie, korrektur: Option<(usize, bool)>) {
    let u = einheit(p);
    p.rect_filled(r, 0.0, FELD);
    let letzter = partie.letzter_stoss();
    let zeilen = letzter.div_ceil(10);
    let (b, h) = (r.width() / 10.0, r.height() / zeilen as f32);
    let zelle = |i: usize| {
        Rect::from_min_size(
            pos2(r.left() + b * (i % 10) as f32, r.top() + h * (i / 10) as f32),
            vec2(b, h),
        )
    };
    // Halbzeit und Schlussspurt wie im Original gelb
    for nr in (letzter - 4..=letzter).chain([partie.modus.halbzeit()]) {
        p.rect_filled(zelle(nr - 1), 0.0, GELB.gamma_multiply(0.75));
    }
    for i in 1..zeilen {
        let y = r.top() + h * i as f32;
        p.hline(r.x_range(), y, Stroke::new(if i == 5 { 2.5 } else { 1.0 }, LINIE));
    }
    for i in 1..10 {
        let x = r.left() + b * i as f32;
        p.vline(x, r.y_range(), Stroke::new(if i == 5 { 2.5 } else { 1.0 }, LINIE));
    }
    if let Some(ueb) = partie.uebertrag {
        let block = Rect::from_min_size(r.min, vec2(r.width(), h * 5.0));
        p.rect_filled(block.shrink(1.5), 0.0, Color32::from_rgb(0xea, 0xe5, 0xd4));
        let c = block.center();
        let w = r.width() * 0.9;
        let punkte = format!("{} Punkte", ueb.punkte);
        let minus = format!("davon Minus {}", ueb.minus);
        let m = Align2::CENTER_CENTER;
        schrift(
            p,
            c - vec2(0.0, h * 1.5),
            m,
            "Übertrag von Tisch 1",
            h * 0.85,
            w,
            TINTE_BLASS,
            false,
        );
        schrift(p, c, m, &punkte, h * 1.6, w, vorzeichenfarbe(ueb.punkte), true);
        schrift(p, c + vec2(0.0, h * 1.5), m, &minus, h * 0.85, w, TINTE_BLASS, false);
    }
    for (i, (s, stand)) in partie.stoesse.iter().zip(partie.verlauf()).enumerate() {
        let z = zelle(partie.versatz() + i);
        let text = tabellenwert(stand, s.wert);
        let farbe = match s.wert {
            0 => TINTE_BLASS,
            w => vorzeichenfarbe(w),
        };
        let g = (h * 0.86).min(b * 0.62);
        schrift(p, z.center(), Align2::CENTER_CENTER, &text, g, b * 0.94, farbe, true);
    }
    if let Some((feld, aendern)) = korrektur {
        let z = zelle(partie.versatz() + feld);
        if aendern {
            p.rect_filled(z, 0.0, GELB);
            schrift(p, z.center(), Align2::CENTER_CENTER, "?", h * 0.86, b, TINTE, true);
        }
        rahmen(p, z.expand(u * 0.4), u * 0.6, ROT);
    }
}

fn fusszeile(p: &Painter, r: Rect, s: &Spiel) {
    let (text, auffaellig) = match s.overlay {
        Overlay::Korrektur { feld, aendern } => {
            let nr = s.partie.versatz() + feld + 1;
            let wert = stoss_text(s.partie.stoesse[feld].wert);
            let text = if aendern {
                let vz = if s.minus { "Minus, " } else { "" };
                format!("Stoß {nr} (bisher {wert}): {vz}neue Ziffer eingeben     ,  abbrechen")
            } else {
                format!("Stoß {nr}: {wert}     4 6 8 2  bewegen     Enter  ändern     ,  fertig")
            };
            (text, true)
        }
        _ if s.numlock_hinweis => ("NumLock ist aus – bitte einschalten".into(), true),
        _ if s.partie.vollstaendig() => (
            "Alle Stöße gezählt     Enter  Ergebnis speichern     /  Korrektur     ,  letzten Stoß zurück".into(),
            true,
        ),
        _ => {
            let enter = if s.laeuft { "Uhr anhalten" } else { "Uhr starten" };
            let text = format!(
                "0–9  Stoß     –  Minus     ,  letzten Stoß zurück     /  Korrektur     Enter  {enter}     *  Menü"
            );
            (text, false)
        }
    };
    let u = einheit(p);
    if auffaellig {
        p.rect_filled(r.expand2(vec2(0.0, u * 0.6)), rund(p), GELB);
    }
    let farbe = if auffaellig { TINTE } else { KREIDE_BLASS };
    schrift(
        p,
        r.center(),
        Align2::CENTER_CENTER,
        &text,
        u * 3.2,
        r.width() * 0.98,
        farbe,
        auffaellig,
    );
}

fn dialog(p: &Painter, titel: &str, zeilen: f32) -> Rect {
    let (r, u) = (p.ctx().content_rect(), einheit(p));
    p.rect_filled(r, 0.0, Color32::from_black_alpha(150));
    let d = Rect::from_center_size(r.center(), vec2(u * 84.0, u * (16.0 + zeilen * 10.0)));
    p.rect_filled(d, rund(p) * 1.5, TUCH_DUNKEL);
    rahmen(p, d, u * 0.3, TUCH);
    let o = pos2(d.center().x, d.top() + u * 6.5);
    schrift(p, o, Align2::CENTER_CENTER, titel, u * 5.0, d.width() * 0.92, KREIDE, true);
    Rect::from_min_max(pos2(d.left() + u * 4.0, d.top() + u * 12.0), d.max - vec2(u * 4.0, u * 2.0))
}

fn menue(ui: &Ui, aus: &mut Vec<Taste>, s: &Spiel) {
    let p = ui.painter();
    let u = einheit(p);
    let r = dialog(p, "Partie", 6.0);
    let hat = !s.partie.stoesse.is_empty();
    let punkte = [
        ("1", 1, "Weiter zählen", true),
        ("2", 2, "Stoß korrigieren", hat),
        ("3", 3, "Vorzeitig beenden, Ergebnis werten", hat),
        ("4", 4, "Aufgabe: mit 0 Punkten werten", true),
        ("5", 5, "Partie verwerfen", true),
        ("0", 0, "Zum Startmenü, später fortsetzen", true),
    ];
    for (i, (k, n, text, aktiv)) in punkte.into_iter().enumerate() {
        let z = Rect::from_min_size(
            pos2(r.left(), r.top() + u * 10.0 * i as f32),
            vec2(r.width(), u * 8.6),
        );
        knopf(ui, aus, z, (k, Taste::Ziffer(n)), text, aktiv);
    }
}

fn frage(ui: &Ui, aus: &mut Vec<Taste>, f: Frage, partie: &Partie) {
    let text = match f {
        Frage::Vorzeitig => {
            format!("Nach {} Stoß mit {} Punkten werten?", partie.gespielt(), partie.punkte())
        }
        Frage::Aufgabe => "Partie mit 0 Punkten werten?".into(),
        Frage::Verwerfen => "Partie endgültig löschen?".into(),
    };
    let p = ui.painter();
    let u = einheit(p);
    let r = dialog(p, &text, 2.0);
    for (i, (k, n, text)) in [("1", 1, "Ja"), ("0", 0, "Nein, zurück")].into_iter().enumerate() {
        let z = Rect::from_min_size(
            pos2(r.left(), r.top() + u * 10.0 * i as f32),
            vec2(r.width(), u * 8.6),
        );
        knopf(ui, aus, z, (k, Taste::Ziffer(n)), text, true);
    }
}
