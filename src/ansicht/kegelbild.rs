//! Zeichnet das Kegelbild im Startmenü und seine Animation.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};

use super::{FELD, GELB, KREIDE_BLASS, LINIE, OCKER, ROT, TUCH_DUNKEL, TUCH_HELL, rahmen, rund};
use crate::kegelspiel::{BALL, KEGEL_LAENGE, KEGELBILD, MITTE, SZENEN, Spiel, TISCH};

// Ablauf in Sekunden
const ANSTOSS: f32 = 1.3;
const BETRACHTEN: f32 = 1.2;
const AUFSTELLEN: f32 = 0.8;

/// 0 bis 1 mit weichem Anfang und Ende
fn weich(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `seit`: Sekunden seit Beginn der Animation; ohne oder davor steht das Bild still.
pub fn zeichnen(p: &Painter, platz: Rect, szene: usize, seit: Option<f64>) {
    // Der Tisch behält seine Form, denn die Stöße sind darauf abgestimmt.
    let rand = 0.07;
    let d = (platz.width() / (TISCH.x + rand)).min(platz.height() / (TISCH.y + rand)) / 2.0;
    let r = Rect::from_center_size(platz.center(), (TISCH + Vec2::splat(rand)) * 2.0 * d);
    let u = d * BALL / 4.2;
    let c = r.center() - MITTE * d;
    let ort = |v: Vec2| c + v * d;
    p.rect_filled(r, rund(p) * 1.5, TUCH_HELL);
    rahmen(p, r, rand * d, TUCH_DUNKEL);
    let [unten, _, oben, rechts, links] = KEGELBILD.map(ort);
    let linien = vec![unten, rechts, oben, links];
    p.add(Shape::closed_line(linien, Stroke::new(u * 0.25, KREIDE_BLASS)));

    let szene = &SZENEN[szene % SZENEN.len()];
    let mut spiel = Spiel::neu(szene);
    let mut t = seit.unwrap_or(-1.0) as f32;
    spiel.laufen(t - ANSTOSS);
    let ende = ANSTOSS + spiel.zeit + BETRACHTEN;
    let zurueck = if spiel.ruhe { weich((t - ende) / AUFSTELLEN) } else { 0.0 };
    if zurueck >= 1.0 {
        t = -1.0;
        spiel = Spiel::neu(szene);
    }

    for (k, platz) in spiel.kegel.iter().zip(KEGELBILD) {
        let fuss = k.fuss + (platz - k.fuss) * zurueck;
        kegel(p, ort(fuss), k.richtung, k.kipp * (1.0 - zurueck), u);
    }
    for (i, farbe) in [ROT, FELD, GELB].into_iter().enumerate() {
        if t >= 0.0 && zurueck > 0.0 {
            ball(p, ort(szene.baelle[i]), farbe, u, zurueck);
            ball(p, ort(spiel.baelle[i]), farbe, u, 1.0 - zurueck);
        } else {
            ball(p, ort(spiel.baelle[i]), farbe, u, 1.0);
        }
    }
    if t >= 0.0 {
        // 30 Bilder je Sekunde genügen und schonen Rechner ohne Grafikkarte.
        p.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        // Der Queue ragt über die Bande, aber nicht in die Schaltflächen.
        let p = p.with_clip_rect(r.expand(u * 5.0));
        queue(&p, ort(szene.baelle[0]), szene.stoss.normalized(), t, u);
    }
}

fn ball(p: &Painter, o: Pos2, farbe: Color32, u: f32, deckung: f32) {
    let f = |f: Color32| f.gamma_multiply(deckung);
    p.circle_filled(o + vec2(u * 0.8, u * 1.1), u * 4.3, f(Color32::from_black_alpha(80)));
    p.circle_filled(o, u * 4.2, f(farbe));
    p.circle_filled(o - vec2(u * 1.3, u * 1.4), u * 0.9, f(Color32::from_white_alpha(150)));
}

/// Kegel von oben; `kipp` 0 = steht, 1 = liegt in `richtung`.
fn kegel(p: &Painter, fuss: Pos2, richtung: Vec2, kipp: f32, u: f32) {
    // Umriss vom Fuß zum Kopf: Lage auf der Achse und Radius
    const FORM: [(f32, f32); 7] = [
        (0.0, 1.5),
        (0.15, 1.95),
        (0.34, 2.2),
        (0.55, 1.75),
        (0.74, 1.05),
        (0.86, 1.15),
        (1.0, 1.35),
    ];
    let achse =
        richtung * u * (KEGEL_LAENGE * 4.2 / BALL) * (kipp * std::f32::consts::FRAC_PI_2).sin();
    let schatten = vec2(u * 0.5, u * 0.7);
    let dunkel = Color32::from_black_alpha(70);
    if kipp < 0.15 {
        p.circle_filled(fuss + schatten, u * 2.3, dunkel);
    } else {
        p.line_segment([fuss + schatten, fuss + achse + schatten], Stroke::new(u * 3.6, dunkel));
    }
    for w in FORM.windows(2) {
        for i in 0..4 {
            let f = i as f32 / 4.0;
            let (lage, radius) = (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
            p.circle_filled(fuss + achse * lage, u * radius, FELD);
        }
    }
    let kopf = fuss + achse;
    p.circle_filled(kopf, u * 1.35, FELD);
    p.circle_filled(kopf, u * 0.9, ROT);
}

/// Queue: einblenden, ausholen, stoßen, ausblenden
fn queue(p: &Painter, ball: Pos2, richtung: Vec2, t: f32, u: f32) {
    let ausholen = weich((t - 0.35) / 0.55);
    let stoss = ((t - 0.95) / (ANSTOSS - 0.95)).clamp(0.0, 1.0).powi(2);
    let abstand = 1.2 + 7.0 * ausholen * (1.0 - stoss) - 1.2 * stoss;
    let nach = weich((t - ANSTOSS) / 0.25) * 3.0;
    let deckung = weich(t / 0.35) * (1.0 - weich((t - ANSTOSS - 0.3) / 0.4));
    if deckung <= 0.0 {
        return;
    }
    let spitze = ball - richtung * u * (4.2 + abstand - nach);
    let quer = vec2(-richtung.y, richtung.x);
    let teil = |von: f32, bis: f32, farbe: Color32| {
        let ecke =
            |s: f32, seite: f32| spitze - richtung * u * s + quer * u * seite * (0.5 + s * 0.012);
        let punkte = vec![ecke(von, -1.0), ecke(von, 1.0), ecke(bis, 1.0), ecke(bis, -1.0)];
        p.add(Shape::convex_polygon(punkte, farbe.gamma_multiply(deckung), Stroke::NONE));
    };
    let schatten = vec2(u * 1.2, u * 1.6);
    let ende = spitze - richtung * u * 60.0;
    p.line_segment(
        [spitze + schatten, ende + schatten],
        Stroke::new(u * 1.3, Color32::from_black_alpha(60).gamma_multiply(deckung)),
    );
    teil(1.2, 60.0, OCKER);
    teil(0.5, 1.8, FELD);
    teil(0.0, 0.6, LINIE);
}
