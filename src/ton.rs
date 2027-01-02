//! Signal zur Halbzeit: berechnete Klänge als WAV, ohne Tonbibliothek.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ton {
    Aus,
    #[default]
    Gong,
    /// Drei Schläge wie im Boxring
    Glocke,
    Dreiklang,
    Tuerklingel,
    Fanfare,
    Pfiff,
    Hupe,
}

/// Teiltöne: Vielfaches des Grundtons, Stärke, Ausklingzeit in s
type Teiltoene = &'static [(f32, f32, f32)];

const RATE: u32 = 22_050;
const METALL: Teiltoene = &[(1.0, 1.0, 1.0), (2.0, 0.7, 0.8), (3.02, 0.45, 0.5), (4.14, 0.3, 0.35)];
const SCHELLE: Teiltoene =
    &[(1.0, 1.0, 0.3), (2.0, 0.55, 0.22), (3.0, 0.35, 0.12), (4.14, 0.2, 0.08)];
const STAB: Teiltoene = &[(1.0, 1.0, 0.55), (2.0, 0.25, 0.3), (4.0, 0.15, 0.12)];

impl Ton {
    pub const ALLE: [Self; 8] = [
        Self::Aus,
        Self::Gong,
        Self::Glocke,
        Self::Dreiklang,
        Self::Tuerklingel,
        Self::Fanfare,
        Self::Pfiff,
        Self::Hupe,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Aus => "aus",
            Self::Gong => "Gong",
            Self::Glocke => "Glocke",
            Self::Dreiklang => "Dreiklang",
            Self::Tuerklingel => "Ding-Dong",
            Self::Fanfare => "Fanfare",
            Self::Pfiff => "Pfiff",
            Self::Hupe => "Hupe",
        }
    }

    /// Der nächste oder vorige Klang, am Ende geht es von vorn los.
    pub fn weiter(self, vor: bool) -> Self {
        let n = Self::ALLE.len();
        Self::ALLE[(self as usize + if vor { 1 } else { n - 1 }) % n]
    }

    /// `None` bei `Aus`
    pub fn wav(self) -> Option<&'static [u8]> {
        static KLAENGE: [OnceLock<Vec<u8>>; 8] = [const { OnceLock::new() }; 8];
        let dauer = match self {
            Self::Aus => return None,
            Self::Gong => 2.6,
            Self::Glocke | Self::Fanfare => 1.8,
            Self::Dreiklang | Self::Tuerklingel => 2.0,
            Self::Pfiff => 1.1,
            Self::Hupe => 1.2,
        };
        Some(KLAENGE[self as usize].get_or_init(|| als_wav(&klang(dauer, |t| self.wert(t)))))
    }

    /// Auslenkung nach `t` Sekunden
    fn wert(self, t: f32) -> f32 {
        // Angeschlagene Töne: (Beginn, Grundton in Hz)
        let schlaege = |teile: Teiltoene, noten: &[(f32, f32)]| -> f32 {
            noten.iter().map(|(ab, hz)| anschlag(teile, *hz, t - ab)).sum()
        };
        match self {
            Self::Aus => 0.0,
            Self::Gong => schlaege(METALL, &[(0.0, 262.0)]),
            Self::Glocke => schlaege(SCHELLE, &[(0.0, 1180.0), (0.28, 1180.0), (0.56, 1180.0)]),
            Self::Dreiklang => schlaege(STAB, &[(0.0, 523.0), (0.25, 659.0), (0.5, 784.0)]),
            Self::Tuerklingel => schlaege(STAB, &[(0.0, 659.0), (0.55, 523.0)]),
            Self::Fanfare => [
                (0.0, 0.14, 523.0),
                (0.18, 0.14, 523.0),
                (0.36, 0.14, 523.0),
                (0.54, 0.34, 784.0),
                (0.92, 0.14, 659.0),
                (1.1, 0.6, 784.0),
            ]
            .iter()
            .map(|(ab, lang, hz)| gehalten(t - ab, *lang) * blaeser(*hz, t))
            .sum(),
            // Trillerpfeife: Die Kugel lässt den Ton flattern.
            Self::Pfiff => {
                let triller = (TAU * 32.0 * t).sin();
                let huelle = gehalten(t, 0.2) + gehalten(t - 0.3, 0.7);
                huelle * (0.65 + 0.35 * triller) * (TAU * 2750.0 * t + 1.6 * triller).sin()
            }
            Self::Hupe => gehalten(t, 1.1) * (blaeser(311.0, t) + blaeser(392.0, t)),
        }
    }
}

fn anschlag(teile: Teiltoene, hz: f32, t: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let ton = |(vielfach, staerke, aus): &(f32, f32, f32)| {
        staerke * (-t / aus).exp() * (TAU * hz * vielfach * t).sin()
    };
    // Kurz einblenden, damit es nicht knackt
    (t / 0.004).min(1.0) * teile.iter().map(ton).sum::<f32>()
}

/// Lautstärke eines gleichmäßig gehaltenen Tons
fn gehalten(t: f32, lang: f32) -> f32 {
    (t / 0.015).min((lang - t) / 0.03).clamp(0.0, 1.0)
}

/// Obertonreicher Klang wie von Blechbläsern
fn blaeser(hz: f32, t: f32) -> f32 {
    (1..=8).map(|n| n as f32).map(|n| (TAU * hz * n * t).sin() / n).sum()
}

fn klang(dauer: f32, wert: impl Fn(f32) -> f32) -> Vec<f32> {
    let anzahl = (dauer * RATE as f32) as usize;
    let werte: Vec<f32> = (0..anzahl)
        .map(|i| i as f32 / RATE as f32)
        .map(|t| wert(t) * ((dauer - t) / 0.1).min(1.0))
        .collect();
    let spitze = werte.iter().fold(0.0_f32, |a, w| a.max(w.abs()));
    werte.iter().map(|w| w / spitze * 0.85).collect()
}

/// 16 Bit, mono
fn als_wav(werte: &[f32]) -> Vec<u8> {
    let laenge = werte.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + laenge as usize);
    w.extend(b"RIFF");
    w.extend((36 + laenge).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16_u32.to_le_bytes());
    w.extend(1_u16.to_le_bytes());
    w.extend(1_u16.to_le_bytes());
    w.extend(RATE.to_le_bytes());
    w.extend((RATE * 2).to_le_bytes());
    w.extend(2_u16.to_le_bytes());
    w.extend(16_u16.to_le_bytes());
    w.extend(b"data");
    w.extend(laenge.to_le_bytes());
    w.extend(werte.iter().flat_map(|x| ((x * 32_767.0) as i16).to_le_bytes()));
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klaenge_sind_gueltige_wav_dateien() {
        assert!(Ton::Aus.wav().is_none());
        for (i, t) in Ton::ALLE.into_iter().enumerate().skip(1) {
            assert_eq!(t as usize, i);
            assert_eq!(t.weiter(true).weiter(false), t);
            let w = t.wav().unwrap();
            let zahl = |o: usize| u32::from_le_bytes(w[o..o + 4].try_into().unwrap()) as usize;
            assert_eq!((&w[..4], &w[8..16]), (&b"RIFF"[..], &b"WAVEfmt "[..]));
            assert_eq!((zahl(4) + 8, zahl(40) + 44), (w.len(), w.len()));
            let werte: Vec<_> =
                w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            assert!(werte.iter().any(|x| *x > 20_000));
            assert!(werte.last().unwrap().abs() < 100);
        }
    }
}
