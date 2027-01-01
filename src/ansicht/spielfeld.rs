//! Die Zähltafel. Aufteilung wie beim alten BK-Scoreboard.

use eframe::egui::{Align2, Color32, Painter, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::tastenfeld::{self, Belegung};
use super::{
    FELD, GELB, KREIDE, KREIDE_BLASS, LINIE, ROT, TINTE, TINTE_BLASS, TUCH, TUCH_DUNKEL, einheit,
    feld, hochkant, knopf, kopf, rahmen, rund, schrift,
};
use crate::app::{Frage, Overlay, Spiel, Taste};
use crate::einstellungen::Einstellungen;
use crate::spiel::{Partie, Teil, tabellenwert, zeit_text};

fn stoss_text(wert: i32) -> String {
    if wert == 0 { "x".into() } else { wert.to_string() }
}

fn vorzeichenfarbe(wert: i32) -> Color32 {
    if wert < 0 { ROT } else { TINTE }
}

/// `pad`: Tastenfeld anzeigen, und ob dessen Ziffern gerade gesperrt sind
pub fn zeichnen(ui: &Ui, aus: &mut Vec<Taste>, s: &Spiel, e: Einstellungen, pad: Option<bool>) {
    let p = ui.painter();
    let u = einheit(p);
    let partie = &s.partie;
    let modus = match partie.teil {
        Teil::Ganz => partie.modus.name().to_owned(),
        Teil::Eins => "2 x 50 · Tisch 1".to_owned(),
        Teil::Zwei => "2 x 50 · Tisch 2".to_owned(),
    };
    let mut r = kopf(p, &modus, &partie.titel());
    let dialog_offen = matches!(s.overlay, Overlay::Menue | Overlay::Frage(_));
    // Was hinter einem Dialog liegt, nimmt keine Eingaben an.
    let mut stumm = Vec::new();
    let tippen = if dialog_offen { &mut stumm } else { &mut *aus };
    if let Some(gesperrt) = pad {
        let (rest, feld) = tastenfeld::aufteilen(ui, r);
        r = rest;
        tastenfeld::zeichnen(ui, tippen, feld, &belegung(s, gesperrt));
    }
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 4.0), r.max);
    let r = Rect::from_min_max(r.min, pos2(r.right(), fuss.top() - u * 1.5));

    let korrektur = match s.overlay {
        Overlay::Korrektur { feld, aendern } => Some((feld, aendern)),
        _ => None,
    };
    let f = if hochkant(p) { flaechen_hoch(r, u) } else { flaechen_quer(r, u) };
    feld(p, f.anzahl, &partie.gespielt().to_string(), "Stoß-Anzahl", TINTE);
    let punkte = partie.punkte();
    feld(p, f.stand, &punkte.to_string(), "Punktestand", vorzeichenfarbe(punkte));
    tabelle(ui, tippen, f.tafel, partie, korrektur);

    let strich = |w: Option<i32>| w.map_or("–".to_owned(), |w| w.to_string());
    for (ort, wert, name) in
        [(f.prognose, partie.prognose(), "Prognose"), (f.halbzeit, partie.halbzeit(), "Halbzeit")]
    {
        feld(p, ort, &strich(wert), name, vorzeichenfarbe(wert.unwrap_or(0)));
    }
    if s.minus && korrektur.is_none() {
        feld(p, f.stoss, "–", "Minus: Ziffer 1 bis 9", ROT);
    } else {
        let wert = partie.stoesse.last().map(|s| s.wert);
        let sichtbar = e.sichtbar(s.blinkt_seit, ui.input(|i| i.time));
        let text = wert.filter(|_| sichtbar).map_or(String::new(), stoss_text);
        feld(p, f.stoss, &text, "Aktueller Stoß", vorzeichenfarbe(wert.unwrap_or(0)));
    }
    let minus = partie.minus_summe();
    let farbe = if minus > 0 { ROT } else { TINTE };
    feld(p, f.minus, &minus.to_string(), "Minus", farbe);
    let pause = !s.laeuft && !partie.vollstaendig();
    let dauer = if pause { "Spieldauer – Uhr steht" } else { "Spieldauer" };
    feld(p, f.dauer, &zeit_text(partie.dauer_ms), dauer, TINTE);

    fusszeile(p, fuss, s, pad.is_some());
    match s.overlay {
        Overlay::Menue => menue(ui, aus, s),
        Overlay::Frage(f) => frage(ui, aus, f, partie),
        _ => {}
    }
}

fn belegung(s: &Spiel, gesperrt: bool) -> Belegung {
    let (komma, enter) = match s.overlay {
        Overlay::Korrektur { aendern: false, .. } => ("Fertig", "Ändern"),
        Overlay::Korrektur { aendern: true, .. } => ("Abbrechen", ""),
        _ if s.partie.vollstaendig() => ("Zurück", "Speichern"),
        _ => ("Zurück", if s.laeuft { "Pause" } else { "Start" }),
    };
    let korrektur = matches!(s.overlay, Overlay::Korrektur { .. });
    let aendern = matches!(s.overlay, Overlay::Korrektur { aendern: true, .. });
    Belegung {
        ziffern: korrektur || !(gesperrt || s.partie.vollstaendig()),
        minus_an: s.minus,
        komma,
        minus: if korrektur && !aendern { "" } else { "Minus" },
        schraeg: if korrektur { "" } else { "Korrektur" },
        menue: if korrektur { "" } else { "Menü" },
        enter,
    }
}

struct Flaechen {
    anzahl: Rect,
    stand: Rect,
    prognose: Rect,
    halbzeit: Rect,
    stoss: Rect,
    minus: Rect,
    dauer: Rect,
    tafel: Rect,
}

/// Aufteilung wie beim alten BK-Scoreboard.
fn flaechen_quer(r: Rect, u: f32) -> Flaechen {
    let luecke = u * 2.5;
    let links = Rect::from_min_size(r.min, vec2(r.width() * 0.63, r.height()));
    let rechts = Rect::from_min_max(pos2(links.right() + luecke, r.top()), r.max);
    let oben_h = r.height() * 0.38;
    let b = links.width() - luecke;
    let anzahl = Rect::from_min_size(links.min, vec2(b * 0.42, oben_h));
    let stand =
        Rect::from_min_size(pos2(anzahl.right() + luecke, links.top()), vec2(b * 0.58, oben_h));
    let halb = (rechts.width() - luecke) / 2.0;
    let klein = vec2(halb, r.height() * 0.19);
    let zeile = |von: f32, bis: f32, breite: f32| {
        let (c, b) = (rechts.center().x, rechts.width() * breite / 2.0);
        Rect::from_min_max(
            pos2(c - b, rechts.top() + rechts.height() * von),
            pos2(c + b, rechts.top() + rechts.height() * bis),
        )
    };
    Flaechen {
        anzahl,
        stand,
        prognose: Rect::from_min_size(rechts.min, klein),
        halbzeit: Rect::from_min_size(pos2(rechts.left() + halb + luecke, rechts.top()), klein),
        stoss: zeile(0.225, 0.61, 0.72),
        minus: zeile(0.635, 0.82, 0.55),
        dauer: zeile(0.845, 1.0, 0.8),
        tafel: Rect::from_min_max(pos2(links.left(), anzahl.bottom() + u), links.max),
    }
}

/// Hochformat: große Werte in zwei Reihen, darunter die Tabelle.
fn flaechen_hoch(r: Rect, u: f32) -> Flaechen {
    let reihe = |von: f32, bis: f32, x: f32, breite: f32| {
        Rect::from_min_max(
            pos2(r.left() + r.width() * x, r.top() + r.height() * von),
            pos2(r.left() + r.width() * (x + breite), r.top() + r.height() * bis),
        )
        .shrink2(vec2(u * 0.7, 0.0))
    };
    Flaechen {
        anzahl: reihe(0.0, 0.27, 0.0, 0.28),
        stand: reihe(0.0, 0.27, 0.28, 0.44),
        stoss: reihe(0.0, 0.27, 0.72, 0.28),
        prognose: reihe(0.29, 0.47, 0.0, 0.24),
        halbzeit: reihe(0.29, 0.47, 0.24, 0.24),
        minus: reihe(0.29, 0.47, 0.48, 0.2),
        dauer: reihe(0.29, 0.47, 0.68, 0.32),
        tafel: reihe(0.49, 1.0, 0.0, 1.0),
    }
}

fn tabelle(
    ui: &Ui,
    aus: &mut Vec<Taste>,
    r: Rect,
    partie: &Partie,
    korrektur: Option<(usize, bool)>,
) {
    let p = ui.painter();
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
        if ui.interact(z, ui.scope_id().with(("stoss", i)), Sense::click()).clicked() {
            aus.push(Taste::Feld(i));
        }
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

fn fusszeile(p: &Painter, r: Rect, s: &Spiel, pad: bool) {
    let (text, auffaellig) = match s.overlay {
        Overlay::Korrektur { feld, aendern } => {
            let nr = s.partie.versatz() + feld + 1;
            let wert = stoss_text(s.partie.stoesse[feld].wert);
            let text = if pad {
                let was = if aendern { "neuen Wert eingeben" } else { "anderen Stoß antippen oder Ändern" };
                format!("Stoß {nr} ({wert}): {was}")
            } else if aendern {
                let vz = if s.minus { "Minus, " } else { "" };
                format!("Stoß {nr} (bisher {wert}): {vz}neue Ziffer eingeben     ,  abbrechen")
            } else {
                format!("Stoß {nr}: {wert}     4 6 8 2  bewegen     Enter  ändern     ,  fertig")
            };
            (text, true)
        }
        // Mit Tastenfeld sind die Tasten beschriftet, hier genügt ein Hinweis.
        _ if pad && s.partie.vollstaendig() => ("Alle Stöße gezählt – bitte speichern".into(), true),
        _ if pad => ("Stoß in der Tabelle antippen, um ihn zu ändern".into(), false),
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
    let d = Rect::from_center_size(
        r.center(),
        vec2((u * 84.0).min(r.width() * 0.94), u * (16.0 + zeilen * 10.0)),
    );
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
