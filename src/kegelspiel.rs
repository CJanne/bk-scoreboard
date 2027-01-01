//! Vereinfachte Physik für die Animation im Startmenü.
//!
//! Maße: Mittelkegel im Ursprung, 1 = Abstand zum Nachbarkegel, y nach unten, Zeit in Sekunden.
//! Rot ist der Spielball. Regelgerecht läuft ein Objektball über Bande ins Kegelbild.

use eframe::egui::{Vec2, vec2};

/// Halbe Spielfläche und Lage ihrer Mitte
pub const TISCH: Vec2 = vec2(2.5, 2.85);
pub const MITTE: Vec2 = vec2(0.0, 0.35);
pub const BALL: f32 = 0.27;
pub const KEGEL: f32 = 0.14;
pub const KEGEL_LAENGE: f32 = 0.68;
pub const KEGELBILD: [Vec2; 5] =
    [vec2(0.0, 1.0), vec2(0.0, 0.0), vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0)];

pub const ROT: usize = 0;
const DT: f32 = 1.0 / 400.0;
const ROLLREIBUNG: f32 = 1.15;
const KEGELREIBUNG: f32 = 3.0;
const FALLZEIT: f32 = 0.3;

/// Rot, Weiß, Gelb und der Stoß auf Rot
#[derive(Clone, Copy, Debug)]
pub struct Szene {
    pub baelle: [Vec2; 3],
    pub stoss: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ursache {
    Ball(usize),
    Kegel(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Kegel {
    pub fuss: Vec2,
    pub richtung: Vec2,
    /// 0 = steht, 1 = liegt
    pub kipp: f32,
    tempo: f32,
    faellt_seit: f32,
    pub ursache: Option<Ursache>,
}

impl Kegel {
    fn umwerfen(&mut self, richtung: Vec2, tempo: f32, ursache: Ursache) {
        self.richtung = richtung.normalized();
        self.tempo = tempo.clamp(0.5, 1.5);
        self.ursache = Some(ursache);
    }

    /// Vom Fuß zum Kopf, von oben gesehen
    pub fn achse(&self) -> Vec2 {
        self.richtung * KEGEL_LAENGE * (self.kipp * std::f32::consts::FRAC_PI_2).sin()
    }

    fn naechster_punkt(&self, p: Vec2) -> Vec2 {
        let a = self.achse();
        let l = a.length_sq();
        let s = if l > 1e-6 { ((p - self.fuss).dot(a) / l).clamp(0.0, 1.0) } else { 0.0 };
        self.fuss + a * s
    }
}

#[derive(Clone, Debug)]
pub struct Spiel {
    pub baelle: [Vec2; 3],
    tempo: [Vec2; 3],
    pub kegel: [Kegel; 5],
    /// Hat der Ball seit dem Anspiel eine Bande berührt?
    pub bande: [bool; 3],
    /// Von Rot getroffene Bälle
    pub getroffen: [bool; 3],
    /// Ein Objektball warf Kegel um, ohne vorher an der Bande gewesen zu sein.
    pub ohne_bande: bool,
    pub ruhe: bool,
    pub zeit: f32,
}

impl Spiel {
    pub fn neu(s: &Szene) -> Self {
        let kegel = KEGELBILD.map(|fuss| Kegel {
            fuss,
            richtung: Vec2::X,
            kipp: 0.0,
            tempo: 0.0,
            faellt_seit: 0.0,
            ursache: None,
        });
        Self {
            baelle: s.baelle,
            tempo: [s.stoss, Vec2::ZERO, Vec2::ZERO],
            kegel,
            bande: [false; 3],
            getroffen: [false; 3],
            ohne_bande: false,
            ruhe: false,
            zeit: 0.0,
        }
    }

    /// Spielt bis `bis` oder bis alles ruht.
    pub fn laufen(&mut self, bis: f32) {
        while self.zeit < bis && !self.ruhe {
            self.schritt();
        }
    }

    fn schritt(&mut self) {
        self.zeit += DT;
        for i in 0..3 {
            let v = self.tempo[i].length();
            self.tempo[i] *= if v > 0.0 { (1.0 - ROLLREIBUNG * DT / v).max(0.0) } else { 0.0 };
            self.baelle[i] += self.tempo[i] * DT;
            for a in 0..2 {
                let (rand, o) = (TISCH[a] - BALL, self.baelle[i][a] - MITTE[a]);
                if o.abs() > rand {
                    self.baelle[i][a] = MITTE[a] + rand * o.signum();
                    self.tempo[i][a] = -self.tempo[i][a].abs() * o.signum() * 0.82;
                    self.bande[i] = true;
                }
            }
        }
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            let d = self.baelle[j] - self.baelle[i];
            let n = d.normalized();
            let v = (self.tempo[i] - self.tempo[j]).dot(n);
            if d.length() < 2.0 * BALL && v > 0.0 {
                self.tempo[i] -= n * v * 0.96;
                self.tempo[j] += n * v * 0.96;
                if i == ROT {
                    self.getroffen[j] = true;
                }
            }
        }
        for k in 0..5 {
            for b in 0..3 {
                self.ball_an_kegel(b, k);
            }
            if self.kegel[k].ursache.is_some() {
                self.kegel_faellt(k);
            }
        }
        self.ruhe = self.tempo.iter().all(|v| *v == Vec2::ZERO)
            && self.kegel.iter().all(|k| k.ursache.is_none() || (k.kipp >= 1.0 && k.tempo == 0.0));
    }

    fn ball_an_kegel(&mut self, b: usize, k: usize) {
        let (ball, tempo) = (self.baelle[b], self.tempo[b]);
        let kegel = &mut self.kegel[k];
        let weg = kegel.naechster_punkt(ball) - ball;
        let n = weg.normalized();
        let tief = BALL + KEGEL - weg.length();
        if tief <= 0.0 {
            return;
        }
        if kegel.ursache.is_none() {
            let v = tempo.length();
            kegel.umwerfen(n * 0.7 + tempo.normalized() * 0.5, v * 0.3, Ursache::Ball(b));
            self.tempo[b] = tempo * 0.94 - n * v * 0.06;
            self.ohne_bande |= b != ROT && !self.bande[b];
        } else {
            // Liegende Kegel schiebt der Ball beiseite.
            kegel.fuss += n * tief;
            self.tempo[b] *= 1.0 - 0.6 * DT;
        }
    }

    fn kegel_faellt(&mut self, k: usize) {
        let kegel = &mut self.kegel[k];
        kegel.faellt_seit += DT;
        kegel.kipp = (kegel.faellt_seit / FALLZEIT).min(1.0).powf(1.6);
        kegel.fuss += kegel.richtung * kegel.tempo * DT;
        kegel.tempo = (kegel.tempo - KEGELREIBUNG * DT).max(0.0);
        let kegel = *kegel;
        for (j, anderer) in self.kegel.iter_mut().enumerate() {
            if j == k || anderer.ursache.is_some() {
                continue;
            }
            let weg = anderer.fuss - kegel.naechster_punkt(anderer.fuss);
            if weg.length() < 1.7 * KEGEL {
                let r = weg.normalized() * 0.6 + kegel.richtung * 0.6;
                anderer.umwerfen(r, kegel.tempo * 0.8, Ursache::Kegel(k));
            }
        }
    }

    #[cfg(test)]
    pub fn gefallen(&self) -> usize {
        self.kegel.iter().filter(|k| k.ursache.is_some()).count()
    }

    #[cfg(test)]
    /// Von Objektbällen gespielt, erst über Bande, und Rot berührt keinen Kegel.
    pub fn regelgerecht(&self) -> bool {
        let rot = self.kegel.iter().any(|k| k.ursache == Some(Ursache::Ball(ROT)));
        !rot && !self.ohne_bande && (self.getroffen[1] || self.getroffen[2])
    }

    #[cfg(test)]
    pub fn durch_kegel(&self) -> usize {
        self.kegel.iter().filter(|k| matches!(k.ursache, Some(Ursache::Kegel(_)))).count()
    }

    #[cfg(test)]
    pub fn durch_ball(&self, b: usize) -> usize {
        self.kegel.iter().filter(|k| k.ursache == Some(Ursache::Ball(b))).count()
    }
}

/// Ausgesuchte Stöße; die Tests prüfen, dass sie regelgerecht sind.
pub const SZENEN: [Szene; 8] = [
    // Weiß über Bande: vier Kegel, zwei davon durch andere Kegel
    Szene {
        baelle: [vec2(-2.08, 0.18), vec2(-1.04, -1.24), vec2(2.06, 2.46)],
        stoss: vec2(4.54, -5.3),
    },
    // Alle fünf Kegel, beide Objektbälle laufen ins Bild
    Szene {
        baelle: [vec2(1.6, 2.3), vec2(-0.22, 2.08), vec2(-2.1, 1.72)],
        stoss: vec2(-6.72, -1.1),
    },
    // Karambolage, beide Objektbälle werfen Kegel um
    Szene {
        baelle: [vec2(2.06, 2.2), vec2(0.18, 1.88), vec2(0.94, 2.72)],
        stoss: vec2(-6.9, 0.36),
    },
    // Nur der Mittelkegel
    Szene {
        baelle: [vec2(1.32, 2.8), vec2(1.76, -1.26), vec2(-2.04, -0.14)],
        stoss: vec2(1.04, -5.96),
    },
    // Rot trifft Weiß und danach Gelb
    Szene {
        baelle: [vec2(-2.1, 2.6), vec2(-1.72, -1.34), vec2(-0.64, -2.0)],
        stoss: vec2(1.22, -5.54),
    },
    // Langball: über die kurze Bande zurück durch die mittlere Reihe
    Szene {
        baelle: [vec2(-2.0, -0.28), vec2(-0.16, 2.34), vec2(-2.02, 1.46)],
        stoss: vec2(4.8, 5.44),
    },
    // Eckball unten rechts, ohne Karambolage
    Szene {
        baelle: [vec2(-1.76, 0.4), vec2(0.74, 2.3), vec2(-1.34, -1.86)],
        stoss: vec2(4.88, 3.64),
    },
    // Eckball oben links, ohne Karambolage
    Szene {
        baelle: [vec2(-1.8, 1.28), vec2(-2.0, -1.56), vec2(-0.7, 2.26)],
        stoss: vec2(0.3, -7.2),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stoesse_sind_regelgerecht() {
        let ende = SZENEN.map(|s| {
            let mut spiel = Spiel::neu(&s);
            spiel.laufen(5.0);
            assert!(spiel.ruhe && spiel.regelgerecht(), "{s:?}");
            spiel
        });
        assert_eq!(ende.each_ref().map(Spiel::gefallen), [4, 5, 3, 1, 3, 3, 4, 4]);
        assert_eq!(ende[0].durch_kegel(), 2);
        assert!(ende[1].durch_ball(1) > 0 && ende[1].durch_ball(2) > 0);
        assert!(ende[2].durch_ball(1) > 0 && ende[2].durch_ball(2) > 0);
        assert!(ende[3].kegel[1].ursache.is_some());
        assert!(ende[4].getroffen[1] && ende[4].getroffen[2]);
    }

    /// Banden, die Weiß vor dem ersten Kegel berührt: 0 = lange, 1 = kurze
    fn banden(s: &Szene) -> Vec<usize> {
        let (mut spiel, mut folge) = (Spiel::neu(s), Vec::new());
        while spiel.gefallen() == 0 && !spiel.ruhe {
            let vorher = spiel.tempo[1];
            spiel.bande[1] = false;
            spiel.schritt();
            if !spiel.bande[1] {
                continue;
            }
            folge.extend((0..2).filter(|a| vorher[*a] * spiel.tempo[1][*a] < 0.0));
        }
        folge
    }

    #[test]
    fn langball_und_eckbaelle() {
        let ende = |i: usize| {
            let mut s = Spiel::neu(&SZENEN[i]);
            s.laufen(5.0);
            s
        };
        let lang = ende(5);
        assert_eq!(banden(&SZENEN[5]), [1]);
        assert_eq!(lang.kegel.map(|k| k.ursache.is_some()), [true, true, true, false, false]);
        for i in [6, 7] {
            let mut b = banden(&SZENEN[i]);
            b.sort_unstable();
            assert_eq!(b, [0, 1], "Eckball {i}");
        }
        for (i, szene) in SZENEN.iter().enumerate().skip(5) {
            let e = ende(i);
            assert!(!e.getroffen[2] && e.baelle[2] == szene.baelle[2]);
        }
    }
}
