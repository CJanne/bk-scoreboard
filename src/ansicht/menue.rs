//! Startmenü, Spielerwahl und Übertrag.

use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Rect, Shape, Stroke, TextEdit, Ui, pos2, vec2,
};

use super::{
    FELD, GELB, KREIDE, KREIDE_BLASS, ROT, TINTE, TUCH_DUNKEL, TUCH_HELL, einheit, knopf, kopf,
    rahmen, rund, schrift, zahl,
};
use crate::app::{JE_SEITE, Taste};
use crate::spiel::{Modus, Partie, Teil, titel};

fn zeile(r: Rect, i: usize, h: f32, abstand: f32) -> Rect {
    Rect::from_min_size(pos2(r.left(), r.top() + (h + abstand) * i as f32), vec2(r.width(), h))
}

pub fn start(ui: &Ui, aus: &mut Vec<Taste>, offen: Option<&Partie>) {
    let p = ui.painter();
    let u = einheit(p);
    let r = kopf(p, "", "BK-Scoreboard");
    let links = Rect::from_min_size(r.min, vec2(r.width() * 0.52, r.height()));
    let links = links.shrink2(vec2(u * 2.0, u * 4.0));
    let mut punkte = vec![
        ("1", Taste::Ziffer(1), "100 Stoß".to_owned()),
        ("2", Taste::Ziffer(2), "50 Stoß".to_owned()),
        ("3", Taste::Ziffer(3), "2 x 50 Stoß".to_owned()),
        ("4", Taste::Ziffer(4), "Statistik".to_owned()),
    ];
    if let Some(o) = offen {
        let text = format!("Fortsetzen: {}, Stoß {}", o.name, o.gespielt());
        punkte.push(("5", Taste::Ziffer(5), text));
    }
    if !cfg!(target_arch = "wasm32") {
        punkte.push(("0", Taste::Ziffer(0), "Ende".to_owned()));
    }
    for (i, (k, t, text)) in punkte.iter().enumerate() {
        knopf(ui, aus, zeile(links, i, u * 10.5, u * 2.2), (k, *t), text, true);
    }
    let bild = Rect::from_min_max(
        pos2(links.right() + u * 6.0, links.top()),
        r.max - vec2(u * 2.0, u * 4.0),
    );
    kegelbild(p, bild);
}

/// Die fünf Kegel in Grundstellung mit Stoßball und beiden Treibbällen.
fn kegelbild(p: &Painter, r: Rect) {
    let u = einheit(p);
    p.rect_filled(r, rund(p) * 1.5, TUCH_HELL);
    rahmen(p, r, u * 1.1, TUCH_DUNKEL);
    let c = r.center() - vec2(0.0, r.height() * 0.08);
    let d = r.width().min(r.height()) * 0.2;
    let ecken = [vec2(0.0, -d), vec2(d, 0.0), vec2(0.0, d), vec2(-d, 0.0)].map(|v| c + v);
    p.add(Shape::closed_line(ecken.to_vec(), Stroke::new(u * 0.25, KREIDE_BLASS)));
    for k in ecken.into_iter().chain([c]) {
        p.circle_filled(k + vec2(u * 0.5, u * 0.7), u * 2.3, Color32::from_black_alpha(70));
        p.circle_filled(k, u * 2.2, FELD);
        p.circle_filled(k, u * 0.9, ROT);
    }
    let baelle = [(vec2(-1.55, 1.75), ROT), (vec2(-0.1, 2.0), FELD), (vec2(1.5, -1.5), GELB)];
    for (o, farbe) in baelle {
        let b = c + o * d;
        p.circle_filled(b + vec2(u * 0.8, u * 1.1), u * 4.3, Color32::from_black_alpha(80));
        p.circle_filled(b, u * 4.2, farbe);
        p.circle_filled(b - vec2(u * 1.3, u * 1.4), u * 0.9, Color32::from_white_alpha(150));
    }
}

pub fn tischwahl(ui: &Ui, aus: &mut Vec<Taste>) {
    let p = ui.painter();
    let u = einheit(p);
    let r = kopf(p, "2 x 50 Stoß", "Welcher Tisch?").shrink2(vec2(u * 12.0, u * 8.0));
    let punkte = [
        ("1", 1, "Tisch 1: Stoß 1 bis 50"),
        ("2", 2, "Tisch 2: Ergebnis übernehmen, Stoß 51 bis 100"),
        ("0", 0, "Zurück"),
    ];
    for (i, (k, n, text)) in punkte.into_iter().enumerate() {
        knopf(ui, aus, zeile(r, i, u * 12.0, u * 3.0), (k, Taste::Ziffer(n)), text, true);
    }
}

fn disziplin(modus: Modus, teil: Teil) -> String {
    match teil {
        Teil::Ganz => modus.name().into(),
        Teil::Eins => "2 x 50 · Tisch 1".into(),
        Teil::Zwei => "2 x 50 · Tisch 2".into(),
    }
}

pub fn spielerwahl(
    ui: &Ui,
    aus: &mut Vec<Taste>,
    modus: Modus,
    teil: Teil,
    seite: usize,
    liste: &[(String, String)],
) {
    const ZIFFERN: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let p = ui.painter();
    let u = einheit(p);
    let r = kopf(p, &disziplin(modus, teil), "Wer spielt?");
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 7.5), r.max);
    let platz = Rect::from_min_max(r.min, pos2(r.right(), fuss.top() - u * 2.0));
    let (b, h) = (platz.width() / 3.0, platz.height() / 3.0);
    if liste.is_empty() {
        let text = "Noch keine Spieler gespeichert.  +  legt einen neuen an.";
        schrift(
            p,
            platz.center(),
            Align2::CENTER_CENTER,
            text,
            u * 5.0,
            platz.width(),
            KREIDE,
            false,
        );
    }
    for (i, (name, verein)) in liste.iter().skip(seite * JE_SEITE).take(JE_SEITE).enumerate() {
        // Anordnung wie auf dem Num-Block: 7 8 9 oben, 1 2 3 unten
        let o = pos2(platz.left() + b * (i % 3) as f32, platz.top() + h * (2 - i / 3) as f32);
        let z = Rect::from_min_size(o, vec2(b, h)).shrink(u);
        let antwort = ui.interact(z, ui.scope_id().with(("spieler", i)), egui::Sense::click());
        p.rect_filled(z, rund(p), if antwort.hovered() { GELB } else { FELD });
        let w = z.width() * 0.9;
        let (c, m) = (z.center(), Align2::CENTER_CENTER);
        let k = z.min + vec2(u * 1.8, u * 1.0);
        schrift(p, k, Align2::LEFT_TOP, ZIFFERN[i], u * 5.0, u * 6.0, super::GRUEN, true);
        schrift(p, c, m, name, u * 5.0, w, TINTE, true);
        schrift(p, c + vec2(0.0, u * 5.0), m, verein, u * 3.4, w, super::TINTE_BLASS, false);
        if antwort.clicked() {
            aus.push(Taste::Ziffer(i as u8 + 1));
        }
    }
    let tasten = [
        ("+", Taste::Plus, "Neuer Spieler", true),
        ("0", Taste::Ziffer(0), "Gast", true),
        (",", Taste::Komma, "Weitere", liste.len() > JE_SEITE),
        ("/", Taste::Menue, "Zurück", true),
    ];
    let fb = (fuss.width() - u * 6.0) / 4.0;
    for (i, (k, t, text, aktiv)) in tasten.into_iter().enumerate() {
        let o = pos2(fuss.left() + (fb + u * 2.0) * i as f32, fuss.top());
        knopf(ui, aus, Rect::from_min_size(o, vec2(fb, fuss.height())), (k, t), text, aktiv);
    }
}

pub fn neuer_spieler(
    ui: &mut Ui,
    aus: &mut Vec<Taste>,
    name: &mut String,
    verein: &mut String,
    feld: &mut usize,
) {
    let p = ui.painter().clone();
    let u = einheit(&p);
    let r = kopf(&p, "", "Neuer Spieler").shrink2(vec2(u * 14.0, u * 5.0));
    let felder =
        [("Name", name, "z. B. Muster, F."), ("Verein / Mannschaft", verein, "freiwillig")];
    for (i, (titel, text, beispiel)) in felder.into_iter().enumerate() {
        let y = r.top() + u * 21.0 * i as f32;
        schrift(&p, pos2(r.left(), y), Align2::LEFT_TOP, titel, u * 4.2, r.width(), KREIDE, false);
        let z = Rect::from_min_size(pos2(r.left(), y + u * 6.0), vec2(r.width(), u * 10.0));
        p.rect_filled(z, rund(&p), FELD);
        let antwort = ui.put(
            z.shrink2(vec2(u * 2.0, u * 1.5)),
            TextEdit::singleline(text)
                .id_salt(("eingabe", i))
                .font(FontId::proportional(u * 5.5))
                .text_color(TINTE)
                .hint_text(beispiel)
                .frame(egui::Frame::NONE)
                .char_limit(40),
        );
        if antwort.clicked() {
            *feld = i;
        }
        if *feld == i {
            rahmen(&p, z, u * 0.6, GELB);
            if !antwort.has_focus() {
                antwort.request_focus();
            }
        }
    }
    let b = (r.width() - u * 3.0) / 2.0;
    let y = r.top() + u * 45.0;
    let weiter = if *feld == 0 { "Weiter" } else { "Spieler übernehmen" };
    for (i, (k, t, text)) in
        [("Enter", Taste::Enter, weiter), ("Esc", Taste::Menue, "Zurück")].into_iter().enumerate()
    {
        let o = pos2(r.left() + (b + u * 3.0) * i as f32, y);
        knopf(ui, aus, Rect::from_min_size(o, vec2(b, u * 9.0)), (k, t), text, true);
    }
}

pub fn uebertrag(ui: &Ui, aus: &mut Vec<Taste>, spieler: &str, eingabe: &[String; 2], feld: usize) {
    let p = ui.painter();
    let u = einheit(p);
    let r = kopf(p, &titel("2 x 50", "Tisch 2"), spieler);
    let m = Align2::CENTER_CENTER;
    let o = pos2(r.center().x, r.top() + u * 6.0);
    schrift(p, o, m, "Ergebnis von Tisch 1 übernehmen", u * 5.5, r.width(), KREIDE, true);
    let b = r.width() * 0.34;
    for (i, name) in ["Punkte", "Minus"].into_iter().enumerate() {
        let x = r.center().x + (i as f32 - 0.5) * (b + u * 4.0);
        let z = Rect::from_center_size(pos2(x, r.top() + u * 33.0), vec2(b, u * 34.0));
        p.rect_filled(z, rund(p), FELD);
        let farbe = if i == 1 || eingabe[i].starts_with('-') { ROT } else { TINTE };
        zahl(p, z, &eingabe[i], farbe);
        if feld == i {
            rahmen(p, z, u * 0.9, GELB);
        }
        let unten = pos2(x, z.bottom() + u * 4.0);
        schrift(p, unten, m, name, u * 4.8, b, KREIDE, feld == i);
    }
    let fuss = Rect::from_min_max(pos2(r.left(), r.bottom() - u * 8.0), r.max);
    let fb = (fuss.width() - u * 4.0) / 3.0;
    let weiter = if feld == 0 { "Weiter zum Minus" } else { "Partie ab Stoß 51" };
    let tasten = [
        ("Enter", Taste::Enter, weiter),
        (",", Taste::Komma, "Ziffer löschen"),
        ("/", Taste::Menue, "Zurück"),
    ];
    for (i, (k, t, text)) in tasten.into_iter().enumerate() {
        let o = pos2(fuss.left() + (fb + u * 2.0) * i as f32, fuss.top());
        knopf(ui, aus, Rect::from_min_size(o, vec2(fb, fuss.height())), (k, t), text, true);
    }
}
