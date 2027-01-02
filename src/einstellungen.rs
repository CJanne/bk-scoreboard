//! Vom Benutzer änderbare Werte.

use serde::{Deserialize, Serialize};

use crate::ton::Ton;

/// Tastenfeld auf dem Bildschirm
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tastenfeld {
    /// Erscheint auf Touch-Geräten von selbst
    #[default]
    Auto,
    An,
    Aus,
}

impl Tastenfeld {
    pub const ALLE: [Self; 3] = [Self::Auto, Self::An, Self::Aus];

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::An => "an",
            Self::Aus => "aus",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Einstellungen {
    /// So oft blinkt ein eingegebener Stoß; 0 schaltet Blinken und Eingabesperre ab
    pub blinken: u32,
    /// Dauer eines Blinkens (einmal sichtbar, einmal dunkel)
    pub blink_ms: u32,
    pub tastenfeld: Tastenfeld,
    /// Wartezeit im Startmenü bis zur Animation; 0 schaltet sie ab
    pub animation_s: u32,
    /// Signal nach Stoß 50 bei 100 Stoß
    pub halbzeit_ton: Ton,
}

impl Default for Einstellungen {
    fn default() -> Self {
        Self {
            blinken: 3,
            blink_ms: 800,
            tastenfeld: Tastenfeld::Auto,
            animation_s: 10,
            halbzeit_ton: Ton::Gong,
        }
    }
}

impl Einstellungen {
    pub const MAX_BLINKEN: u32 = 9;
    /// Schneller als 2,5-mal je Sekunde soll es nicht blinken (Schutz vor Flackerreizen).
    pub const MIN_MS: u32 = 400;
    pub const MAX_MS: u32 = 2000;
    pub const SCHRITT_MS: u32 = 200;

    /// Bringt Werte aus Datei oder Datenbank in den zulässigen Bereich.
    pub fn begrenzt(self) -> Self {
        Self {
            blinken: self.blinken.min(Self::MAX_BLINKEN),
            blink_ms: self.blink_ms.clamp(Self::MIN_MS, Self::MAX_MS),
            animation_s: self.animation_s.min(60),
            ..self
        }
    }

    pub fn animation_stellen(&mut self, mehr: bool) {
        const STUFEN: [u32; 6] = [0, 5, 10, 20, 30, 60];
        let jetzt = self.animation_s;
        let neu = if mehr {
            STUFEN.into_iter().find(|s| *s > jetzt)
        } else {
            STUFEN.into_iter().rev().find(|s| *s < jetzt)
        };
        self.animation_s = neu.unwrap_or(jetzt);
    }

    /// Zeit, in der es nach einer Eingabe blinkt und keine weitere Ziffer zählt.
    pub fn sperre_ms(self) -> u32 {
        self.blinken * self.blink_ms
    }

    pub fn blinkt(self, seit: Option<f64>, zeit: f64) -> bool {
        seit.is_some_and(|ab| (zeit - ab) * 1000.0 < f64::from(self.sperre_ms()))
    }

    /// Millisekunden bis zum nächsten Hell-Dunkel-Wechsel, `None` nach dem Blinken
    pub fn bis_wechsel(self, seit: Option<f64>, zeit: f64) -> Option<f64> {
        let ab = seit.filter(|_| self.blinkt(seit, zeit))?;
        let halb = f64::from(self.blink_ms) / 2.0;
        Some(halb - ((zeit - ab) * 1000.0).rem_euclid(halb))
    }

    /// Erst sichtbar, dann dunkel: Der Wert ist sofort lesbar und bleibt am Ende stehen.
    pub fn sichtbar(self, seit: Option<f64>, zeit: f64) -> bool {
        !self.blinkt(seit, zeit)
            || seit.is_none_or(|ab| ((zeit - ab) * 1000.0 / f64::from(self.blink_ms)).fract() < 0.5)
    }
}
