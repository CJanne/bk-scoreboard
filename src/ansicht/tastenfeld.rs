//! Num-Block auf dem Bildschirm für Telefone und Tablets.

use eframe::egui::{Align2, Rect, Sense, Ui, pos2, vec2};

use super::{
    FELD, GELB, GRUEN, KREIDE, KREIDE_BLASS, TINTE, TUCH_DUNKEL, TUCH_HELL, einheit, hochkant,
    rund, schrift,
};
use crate::app::Taste;

pub struct Belegung {
    /// Ziffern annehmen; gesperrt erscheinen sie blass
    pub ziffern: bool,
    /// Minus ist vorgemerkt
    pub minus_an: bool,
    /// Beschriftungen; leer = Taste ohne Funktion
    pub komma: &'static str,
    pub minus: &'static str,
    pub schraeg: &'static str,
    pub menue: &'static str,
    pub enter: &'static str,
}

/// Teilt die Fläche in Anzeige und Tastenfeld: hochkant darunter, quer daneben.
pub fn aufteilen(ui: &Ui, r: Rect) -> (Rect, Rect) {
    let p = ui.painter();
    let luecke = einheit(p) * 2.0;
    if hochkant(p) {
        let y = r.bottom() - r.height() * 0.42;
        (
            Rect::from_min_max(r.min, pos2(r.right(), y - luecke)),
            Rect::from_min_max(pos2(r.left(), y), r.max),
        )
    } else {
        let x = r.right() - r.width() * 0.34;
        (
            Rect::from_min_max(r.min, pos2(x - luecke, r.bottom())),
            Rect::from_min_max(pos2(x, r.top()), r.max),
        )
    }
}

pub fn zeichnen(ui: &Ui, aus: &mut Vec<Taste>, r: Rect, b: &Belegung) {
    let p = ui.painter();
    let u = einheit(p);
    let (sb, sh) = (r.width() / 4.0, r.height() / 4.0);
    let z = |n: u8| (Taste::Ziffer(n), b.ziffern);
    let tasten = [
        (0, 0, 1, "7", z(7)),
        (1, 0, 1, "8", z(8)),
        (2, 0, 1, "9", z(9)),
        (0, 1, 1, "4", z(4)),
        (1, 1, 1, "5", z(5)),
        (2, 1, 1, "6", z(6)),
        (0, 2, 1, "1", z(1)),
        (1, 2, 1, "2", z(2)),
        (2, 2, 1, "3", z(3)),
        (0, 3, 2, "0", z(0)),
        (3, 0, 1, b.komma, (Taste::Komma, true)),
        (3, 1, 1, b.minus, (Taste::Minus, true)),
        (3, 2, 1, b.schraeg, (Taste::Schraeg, true)),
        (2, 3, 1, b.menue, (Taste::Menue, true)),
        (3, 3, 1, b.enter, (Taste::Enter, true)),
    ];
    for (spalte, zeile, breite, text, (taste, aktiv)) in tasten {
        if text.is_empty() {
            continue;
        }
        let o = pos2(r.left() + sb * spalte as f32, r.top() + sh * zeile as f32);
        let k = Rect::from_min_size(o, vec2(sb * breite as f32, sh)).shrink(u * 0.5);
        let antwort =
            ui.interact(k, ui.scope_id().with(("tastenfeld", spalte, zeile)), Sense::click());
        let ziffer = matches!(taste, Taste::Ziffer(_));
        let gedrueckt = antwort.is_pointer_button_down_on();
        let (grund, farbe) = match taste {
            _ if aktiv && gedrueckt => (GELB, TINTE),
            Taste::Minus if b.minus_an => (GELB, TINTE),
            Taste::Ziffer(_) if aktiv => (FELD, TINTE),
            Taste::Ziffer(_) => (TUCH_HELL, KREIDE_BLASS),
            Taste::Enter => (GRUEN, KREIDE),
            _ => (TUCH_DUNKEL, KREIDE),
        };
        p.rect_filled(k, rund(p), grund);
        let g = if ziffer { k.height() * 0.62 } else { (k.height() * 0.34).min(u * 5.0) };
        schrift(p, k.center(), Align2::CENTER_CENTER, text, g, k.width() * 0.88, farbe, true);
        if aktiv && antwort.clicked() {
            aus.push(taste);
        }
    }
}
