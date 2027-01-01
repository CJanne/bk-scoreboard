//! Zeichnen der Bildschirme. Jede Schaltfläche liefert dieselbe `Taste` wie der Num-Block.

mod ergebnis;
mod menue;
mod spielfeld;
mod statistik;

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use crate::app::{Ansicht, App, Taste};

pub const TUCH: Color32 = Color32::from_rgb(0x0d, 0x35, 0x29);
pub const TUCH_DUNKEL: Color32 = Color32::from_rgb(0x08, 0x24, 0x1c);
pub const TUCH_HELL: Color32 = Color32::from_rgb(0x1a, 0x50, 0x3e);
pub const FELD: Color32 = Color32::from_rgb(0xf7, 0xf4, 0xea);
pub const LINIE: Color32 = Color32::from_rgb(0xc9, 0xc4, 0xb2);
pub const TINTE: Color32 = Color32::from_rgb(0x14, 0x12, 0x0e);
pub const TINTE_BLASS: Color32 = Color32::from_rgb(0x5d, 0x59, 0x4d);
pub const KREIDE: Color32 = Color32::from_rgb(0xe9, 0xee, 0xe4);
pub const KREIDE_BLASS: Color32 = Color32::from_rgb(0xa9, 0xc2, 0xb5);
pub const ROT: Color32 = Color32::from_rgb(0xc4, 0x16, 0x1c);
pub const GELB: Color32 = Color32::from_rgb(0xf6, 0xe2, 0x7a);
pub const OCKER: Color32 = Color32::from_rgb(0xb8, 0x76, 0x00);
pub const GRUEN: Color32 = Color32::from_rgb(0x14, 0x56, 0x3f);

pub fn einrichten(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let schriften: [(&str, &'static [u8]); 2] = [
        ("barlow", include_bytes!("../../assets/BarlowCondensed-Medium.ttf")),
        ("barlow-fett", include_bytes!("../../assets/BarlowCondensed-SemiBold.ttf")),
    ];
    for (name, daten) in schriften {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(daten)));
    }
    let ersatz = f.families[&FontFamily::Proportional].clone();
    let mut fett = vec!["barlow-fett".to_owned()];
    fett.extend(ersatz);
    f.families.insert(fett_familie(), fett);
    f.families.entry(FontFamily::Proportional).or_default().insert(0, "barlow".into());
    ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Light);
}

fn fett_familie() -> FontFamily {
    FontFamily::Name("fett".into())
}

/// Text mit Höhe `groesse`, verkleinert auf `breite` und nach sichtbarer Tinte ausgerichtet.
#[allow(clippy::too_many_arguments)]
pub fn schrift(
    p: &Painter,
    pos: Pos2,
    anker: Align2,
    text: &str,
    groesse: f32,
    breite: f32,
    farbe: Color32,
    fett: bool,
) {
    if text.is_empty() {
        return;
    }
    let familie = if fett { fett_familie() } else { FontFamily::Proportional };
    let setzen = |g: f32| p.layout_no_wrap(text.to_owned(), FontId::new(g, familie.clone()), farbe);
    let mut galley = setzen(groesse.max(4.0));
    if galley.size().x > breite {
        galley = setzen((groesse * breite / galley.size().x * 0.99).max(4.0));
    }
    let ziel = anker.anchor_size(pos, galley.size());
    p.galley(ziel.min, galley, farbe);
}

/// Große Ziffern, optisch in der Feldmitte.
pub fn zahl(p: &Painter, r: Rect, text: &str, farbe: Color32) {
    if text.is_empty() {
        return;
    }
    let setzen = |g: f32| p.layout_no_wrap(text.to_owned(), FontId::new(g, fett_familie()), farbe);
    let mut g = r.height() * 1.05;
    let mut galley = setzen(g);
    let breite = r.width() * 0.88;
    if galley.size().x > breite {
        g *= breite / galley.size().x;
        galley = setzen(g);
    }
    let tinte = galley.mesh_bounds;
    p.galley(r.center() - tinte.center().to_vec2(), galley, farbe);
}

/// Helles Feld mit Beschriftung darunter; `r` umfasst beides.
pub fn feld(p: &Painter, r: Rect, text: &str, beschriftung: &str, farbe: Color32) {
    let h = (r.height() * 0.2).min(einheit(p) * 3.6);
    let karte = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - h));
    p.rect_filled(karte, rund(p), FELD);
    zahl(p, karte, text, farbe);
    let unten = Rect::from_min_max(pos2(r.left(), karte.bottom()), r.max);
    schrift(
        p,
        unten.center(),
        Align2::CENTER_CENTER,
        beschriftung,
        h * 0.86,
        r.width(),
        KREIDE,
        false,
    );
}

/// 1 % der kleineren Bildschirmkante (bezogen auf 4:3): Maß für Schrift und Abstände.
pub fn einheit(p: &Painter) -> f32 {
    let s = p.ctx().content_rect().size();
    s.y.min(s.x * 0.75) / 100.0
}

pub fn rund(p: &Painter) -> f32 {
    einheit(p) * 0.9
}

pub fn knopf(
    ui: &Ui,
    aus: &mut Vec<Taste>,
    r: Rect,
    taste: (&str, Taste),
    text: &str,
    aktiv: bool,
) {
    let p = ui.painter();
    let u = einheit(p);
    let antwort = ui.interact(r, ui.scope_id().with(("knopf", taste.0, text)), Sense::click());
    let hell = aktiv && antwort.hovered();
    p.rect_filled(
        r,
        rund(p),
        if hell {
            GELB
        } else if aktiv {
            FELD
        } else {
            TUCH_HELL
        },
    );
    // „Enter“ und „Esc“ brauchen eine breitere Kappe als einzelne Zeichen.
    let kh = r.height() * 0.68;
    let kb = kh * if taste.0.len() > 1 { 0.5 + 0.28 * taste.0.len() as f32 } else { 1.0 };
    let kappe = Rect::from_min_size(
        pos2(r.left() + r.height() * 0.16, r.center().y - kh / 2.0),
        vec2(kb, kh),
    );
    let blass = TUCH.gamma_multiply(0.6);
    p.rect_filled(kappe, rund(p) * 0.7, if aktiv { GRUEN } else { blass });
    let farbe = if aktiv { FELD } else { KREIDE_BLASS };
    let g = r.height() * 0.5;
    schrift(
        p,
        kappe.center(),
        Align2::CENTER_CENTER,
        taste.0,
        g,
        kappe.width() * 0.94,
        farbe,
        true,
    );
    schrift(
        p,
        pos2(kappe.right() + u * 1.2, r.center().y),
        Align2::LEFT_CENTER,
        text,
        g,
        r.right() - kappe.right() - u * 2.0,
        if aktiv { TINTE } else { KREIDE_BLASS },
        false,
    );
    if aktiv && antwort.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        aus.push(taste.1);
    }
}

/// Zeichnet Hintergrund und Kopfzeile, liefert die verbleibende Fläche.
pub fn kopf(p: &Painter, links: &str, mitte: &str) -> Rect {
    let r = p.ctx().content_rect();
    let u = einheit(p);
    p.rect_filled(r, 0.0, TUCH);
    let leiste = Rect::from_min_size(r.min, vec2(r.width(), u * 9.0));
    p.rect_filled(leiste, 0.0, TUCH_DUNKEL);
    let seite = r.width() * 0.17;
    let uhr = chrono::Local::now().format("%d.%m.%Y  %H:%M").to_string();
    let (l, m, re) = (leiste.left_center(), leiste.center(), leiste.right_center());
    schrift(
        p,
        l + vec2(u * 2.0, 0.0),
        Align2::LEFT_CENTER,
        links,
        u * 3.6,
        seite,
        KREIDE_BLASS,
        false,
    );
    schrift(p, m, Align2::CENTER_CENTER, mitte, u * 6.2, r.width() * 0.6, KREIDE, true);
    schrift(
        p,
        re - vec2(u * 2.0, 0.0),
        Align2::RIGHT_CENTER,
        &uhr,
        u * 3.6,
        seite,
        KREIDE_BLASS,
        false,
    );
    Rect::from_min_max(pos2(r.left(), leiste.bottom()), r.max).shrink(u * 2.0)
}

/// Linienzug über eine gemeinsame Wertachse; Beschriftung steht direkt am Linienende.
pub struct Linie<'a> {
    pub punkte: Vec<(f32, f32)>,
    pub farbe: Color32,
    pub name: &'a str,
    /// Einzelwerte als Punkte hervorheben
    pub marken: bool,
}

pub fn diagramm(p: &Painter, r: Rect, linien: &[Linie<'_>], null: bool) {
    let u = einheit(p);
    p.rect_filled(r, rund(p), FELD);
    let alle = || linien.iter().flat_map(|l| l.punkte.iter().copied());
    if alle().count() == 0 {
        return;
    }
    let grenze =
        |f: fn(f32, f32) -> f32, w: fn((f32, f32)) -> f32, s: f32| alle().map(w).fold(s, f);
    let (x0, x1) = (grenze(f32::min, |a| a.0, f32::MAX), grenze(f32::max, |a| a.0, f32::MIN));
    let (mut y0, mut y1) =
        (grenze(f32::min, |a| a.1, f32::MAX), grenze(f32::max, |a| a.1, f32::MIN));
    if null {
        y0 = y0.min(0.0);
    }
    if y1 - y0 < 2.0 {
        (y0, y1) = (y0 - 1.0, y1 + 1.0);
    }
    let innen = Rect::from_min_max(r.min + vec2(u * 7.0, u * 5.5), r.max - vec2(u * 2.5, u * 4.5));
    let ort = |(x, y): (f32, f32)| {
        pos2(
            egui::remap(x, x0..=x1.max(x0 + 1.0), innen.x_range()),
            egui::remap(y, y0..=y1, innen.bottom()..=innen.top()),
        )
    };
    let g = u * 2.7;
    for t in [0.0, 0.5, 1.0] {
        let w = y0 + (y1 - y0) * t;
        let y = ort((x0, w)).y;
        p.hline(innen.x_range(), y, Stroke::new(1.0, LINIE));
        let text = format!("{w:.0}");
        schrift(
            p,
            pos2(innen.left() - u, y),
            Align2::RIGHT_CENTER,
            &text,
            g,
            u * 6.0,
            TINTE_BLASS,
            false,
        );
    }
    for (x, anker) in [(x0, Align2::LEFT_TOP), (x1, Align2::RIGHT_TOP)] {
        let o = pos2(ort((x, y0)).x, innen.bottom() + u * 0.5);
        schrift(p, o, anker, &format!("{x:.0}"), g, u * 10.0, TINTE_BLASS, false);
    }
    let mut lx = innen.left();
    for l in linien {
        let o: Vec<Pos2> = l.punkte.iter().map(|q| ort(*q)).collect();
        if l.marken {
            for q in &o {
                p.circle_filled(*q, u * 0.7, l.farbe);
            }
        }
        p.line(o, Stroke::new(u * 0.45, l.farbe));
        let y = r.top() + u * 2.8;
        p.hline(lx..=lx + u * 3.0, y, Stroke::new(u * 0.6, l.farbe));
        schrift(
            p,
            pos2(lx + u * 4.0, y),
            Align2::LEFT_CENTER,
            l.name,
            u * 3.0,
            u * 30.0,
            TINTE,
            false,
        );
        lx += u * (7.0 + 1.35 * l.name.chars().count() as f32);
    }
}

/// Spielanalyse als Zellenreihe: Bezeichnung oben, Anzahl unten.
pub fn analyse(p: &Painter, r: Rect, spalten: &[(String, usize)]) {
    let b = r.width() / spalten.len() as f32;
    let u = einheit(p);
    for (i, (name, n)) in spalten.iter().enumerate() {
        let zelle =
            Rect::from_min_size(pos2(r.left() + b * i as f32, r.top()), vec2(b, r.height()))
                .shrink2(vec2(u * 0.4, 0.0));
        let farbe = if name == "Minus" && *n > 0 { ROT } else { TINTE };
        feld(p, zelle, &n.to_string(), name, farbe);
    }
}

pub fn zeichnen(app: &mut App, ui: &mut Ui) -> Vec<Taste> {
    let mut aus = Vec::new();
    match &mut app.ansicht {
        Ansicht::NeuerSpieler { name, verein, feld, .. } => {
            menue::neuer_spieler(ui, &mut aus, name, verein, feld);
        }
        Ansicht::Start => menue::start(ui, &mut aus, app.offene()),
        Ansicht::TischWahl => menue::tischwahl(ui, &mut aus),
        Ansicht::SpielerWahl { modus, teil, seite } => {
            let liste = crate::statistik::bekannte_spieler(&app.partien);
            menue::spielerwahl(ui, &mut aus, *modus, *teil, *seite, &liste);
        }
        Ansicht::Uebertrag { name, verein, eingabe, feld } => {
            menue::uebertrag(ui, &mut aus, &crate::spiel::titel(name, verein), eingabe, *feld);
        }
        Ansicht::Spiel(s) => spielfeld::zeichnen(ui, &mut aus, s),
        Ansicht::Ergebnis { .. } | Ansicht::Rangliste { .. } | Ansicht::Spieler(_) => {
            statistik_oder_ergebnis(app, ui, &mut aus);
        }
    }
    meldungen(app, ui.painter());
    aus
}

fn statistik_oder_ergebnis(app: &App, ui: &Ui, aus: &mut Vec<Taste>) {
    match &app.ansicht {
        Ansicht::Ergebnis { id, loeschen, .. } => match app.partie(id) {
            Some(p) => ergebnis::zeichnen(ui, aus, p, *loeschen),
            None => {
                kopf(ui.painter(), "", "Partie nicht gefunden");
            }
        },
        Ansicht::Rangliste { modus, auswahl } => {
            statistik::rangliste(ui, aus, *modus, &app.rangliste(*modus), *auswahl);
        }
        Ansicht::Spieler(l) => {
            let werte = app.rangliste(l.modus).into_iter().find(|s| {
                s.name.to_lowercase() == l.name.to_lowercase()
                    && s.verein.to_lowercase() == l.verein.to_lowercase()
            });
            statistik::spieler(ui, aus, l, werte.as_ref(), &app.partien_von(l));
        }
        _ => {}
    }
}

fn meldungen(app: &App, p: &Painter) {
    let (r, u) = (p.ctx().content_rect(), einheit(p));
    let balken = |y: f32, text: &str, fehler: bool| {
        let b = Rect::from_center_size(pos2(r.center().x, y), vec2(r.width() * 0.8, u * 6.5));
        p.rect_filled(b, rund(p), if fehler { ROT } else { GELB });
        let farbe = if fehler { Color32::WHITE } else { TINTE };
        schrift(
            p,
            b.center(),
            Align2::CENTER_CENTER,
            text,
            u * 3.8,
            b.width() * 0.96,
            farbe,
            false,
        );
    };
    if let Some((text, fehler)) = &app.meldung {
        balken(r.bottom() - u * 13.0, text, *fehler);
    }
    if let Some(e) = &app.db_fehler {
        balken(
            r.top() + u * 13.0,
            &format!("Partien werden NICHT dauerhaft gespeichert! {e}"),
            true,
        );
    }
}

pub fn rahmen(p: &Painter, r: Rect, breite: f32, farbe: Color32) {
    p.rect_stroke(r, rund(p) * 0.5, Stroke::new(breite, farbe), StrokeKind::Inside);
}
