//! Rechenkern: eine Partie Billardkegeln „in die Vollen“. Ohne Oberfläche, ohne Speicher.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modus {
    Stoss50,
    Stoss100,
    ZweiMal50,
}

impl Modus {
    pub const ALLE: [Modus; 3] = [Modus::Stoss100, Modus::Stoss50, Modus::ZweiMal50];

    pub fn name(self) -> &'static str {
        match self {
            Modus::Stoss50 => "50 Stoß",
            Modus::Stoss100 => "100 Stoß",
            Modus::ZweiMal50 => "2 x 50 Stoß",
        }
    }

    /// Stoßzahl der vollständigen Partie.
    pub fn stoesse(self) -> usize {
        match self {
            Modus::Stoss50 => 50,
            _ => 100,
        }
    }

    /// Stoßzahl, nach der das Halbzeitergebnis feststeht.
    pub fn halbzeit(self) -> usize {
        self.stoesse() / 2
    }
}

/// Bei 2 x 50 zählt jeder Tisch auf einem eigenen PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Teil {
    Ganz,
    /// Stoß 1 bis 50 am ersten Tisch
    Eins,
    /// Stoß 51 bis 100 am zweiten Tisch, mit Übertrag
    Zwei,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Offen,
    Beendet,
    /// Aus nicht vorhersehbaren Gründen beendet: erzieltes Ergebnis zählt (§ 3 (1) 3)
    Vorzeitig,
    /// Aufgegeben: null Punkte (§ 3 (1) 2)
    Aufgabe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stoss {
    pub wert: i32,
    /// Spielzeit in Millisekunden, als der Stoß gebucht wurde
    pub zeit_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Uebertrag {
    pub punkte: i32,
    /// Summe der Minuspunkte, positiv
    pub minus: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partie {
    pub id: String,
    pub name: String,
    pub verein: String,
    pub modus: Modus,
    pub teil: Teil,
    /// Unixzeit in Millisekunden
    pub beginn: i64,
    pub dauer_ms: u64,
    pub uebertrag: Option<Uebertrag>,
    pub stoesse: Vec<Stoss>,
    pub status: Status,
    /// IDs der Teilpartien, aus denen diese Partie zusammengeführt wurde
    #[serde(default)]
    pub quellen: Vec<String>,
}

impl Partie {
    pub fn neu(
        name: &str,
        verein: &str,
        modus: Modus,
        teil: Teil,
        uebertrag: Option<Uebertrag>,
        beginn: i64,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.trim().to_owned(),
            verein: verein.trim().to_owned(),
            modus,
            teil,
            beginn,
            dauer_ms: 0,
            uebertrag,
            stoesse: Vec::new(),
            status: Status::Offen,
            quellen: Vec::new(),
        }
    }

    pub fn titel(&self) -> String {
        titel(&self.name, &self.verein)
    }

    /// Anzahl Stöße, die als Übertrag vom ersten Tisch kommen.
    pub fn versatz(&self) -> usize {
        if self.uebertrag.is_some() { 50 } else { 0 }
    }

    /// Stoßnummer, mit der an diesem Tisch Schluss ist.
    pub fn letzter_stoss(&self) -> usize {
        match self.teil {
            Teil::Eins => 50,
            _ => self.modus.stoesse(),
        }
    }

    pub fn gespielt(&self) -> usize {
        self.versatz() + self.stoesse.len()
    }

    pub fn vollstaendig(&self) -> bool {
        self.gespielt() >= self.letzter_stoss()
    }

    pub fn punkte(&self) -> i32 {
        self.uebertrag.map_or(0, |u| u.punkte) + self.stoesse.iter().map(|s| s.wert).sum::<i32>()
    }

    /// Gewertetes Ergebnis; eine aufgegebene Partie zählt null.
    pub fn ergebnis(&self) -> i32 {
        if self.status == Status::Aufgabe { 0 } else { self.punkte() }
    }

    /// Summe der Minuspunkte als positive Zahl.
    pub fn minus_summe(&self) -> i32 {
        self.uebertrag.map_or(0, |u| u.minus)
            - self.stoesse.iter().map(|s| s.wert.min(0)).sum::<i32>()
    }

    /// Bucht einen Stoß. `false`, wenn die Partie schon vollständig ist.
    pub fn stoss(&mut self, wert: i32) -> bool {
        if self.vollstaendig() {
            return false;
        }
        self.stoesse.push(Stoss { wert, zeit_ms: self.dauer_ms });
        true
    }

    pub fn zuruecknehmen(&mut self) -> Option<Stoss> {
        self.stoesse.pop()
    }

    /// Ändert einen bereits gebuchten Stoß (Index an diesem Tisch).
    pub fn korrigieren(&mut self, index: usize, wert: i32) -> bool {
        match self.stoesse.get_mut(index) {
            Some(s) => {
                s.wert = wert;
                true
            }
            None => false,
        }
    }

    /// Punktestand nach jedem Stoß dieses Tisches, Übertrag eingerechnet.
    pub fn verlauf(&self) -> Vec<i32> {
        let mut stand = self.uebertrag.map_or(0, |u| u.punkte);
        self.stoesse
            .iter()
            .map(|s| {
                stand += s.wert;
                stand
            })
            .collect()
    }

    /// Punktestand zur Halbzeit, sobald er feststeht.
    pub fn halbzeit(&self) -> Option<i32> {
        if let Some(u) = self.uebertrag {
            return Some(u.punkte);
        }
        self.verlauf().get(self.modus.halbzeit() - 1).copied()
    }

    /// Hochrechnung auf die volle Partie mit dem bisherigen Schnitt.
    pub fn prognose(&self) -> Option<i32> {
        hochrechnen(self.punkte(), self.gespielt(), self.modus.stoesse())
    }

    /// Prognose, wie sie nach jedem einzelnen Stoß angezeigt wurde.
    pub fn prognosen(&self) -> Vec<i32> {
        self.verlauf()
            .iter()
            .enumerate()
            .filter_map(|(i, p)| hochrechnen(*p, self.versatz() + i + 1, self.modus.stoesse()))
            .collect()
    }
}

pub fn titel(name: &str, verein: &str) -> String {
    if verein.is_empty() { name.to_owned() } else { format!("{name} ({verein})") }
}

fn hochrechnen(punkte: i32, gespielt: usize, gesamt: usize) -> Option<i32> {
    (gespielt > 0).then(|| (f64::from(punkte) * gesamt as f64 / gespielt as f64).round() as i32)
}

/// Feldinhalt der Tabelle: laufender Stand, davon nur die letzten zwei Stellen.
pub fn tabellenwert(stand: i32, wert: i32) -> String {
    if wert == 0 {
        "x".to_owned()
    } else if stand < 0 {
        format!("-{}", -stand % 100)
    } else if stand >= 100 {
        format!("{:02}", stand % 100)
    } else {
        stand.to_string()
    }
}

pub fn zeit_text(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn partie(modus: Modus, werte: &[i32]) -> Partie {
        let mut p = Partie::neu("Test, A.", "Verein", modus, Teil::Ganz, None, 0);
        for (i, w) in werte.iter().enumerate() {
            p.dauer_ms = (i as u64 + 1) * 20_000;
            assert!(p.stoss(*w));
        }
        p
    }

    /// Stoßverteilung aus dem Screenshot „Endergebnis“ des alten Programms.
    pub fn original() -> Partie {
        let mut w = Vec::new();
        for (wert, n) in [(1, 21), (2, 15), (3, 14), (4, 14), (5, 9), (0, 21), (-3, 5), (-4, 1)] {
            w.extend(std::iter::repeat_n(wert, n));
        }
        partie(Modus::Stoss100, &w)
    }

    #[test]
    fn prognose_wie_im_original() {
        // 174 Punkte nach 99 Stoß ergaben im alten Programm 176.
        let mut w = vec![2; 87];
        w.extend([0; 12]);
        let p = partie(Modus::Stoss100, &w);
        assert_eq!((p.gespielt(), p.punkte(), p.prognose()), (99, 174, Some(176)));
        assert_eq!(p.prognosen().last(), Some(&176));
    }

    #[test]
    fn ergebnis_wie_im_original() {
        let p = original();
        assert!(p.vollstaendig());
        assert_eq!((p.punkte(), p.minus_summe()), (175, 19));
    }

    #[test]
    fn minus_und_negativer_stand() {
        let p = partie(Modus::Stoss50, &[-2, 1, -6]);
        assert_eq!((p.punkte(), p.minus_summe(), p.prognose()), (-7, 8, Some(-117)));
        assert_eq!(p.verlauf(), [-2, -1, -7]);
    }

    #[test]
    fn ohne_stoss_keine_prognose() {
        assert_eq!(partie(Modus::Stoss50, &[]).prognose(), None);
    }

    #[test]
    fn nimmt_nach_dem_letzten_stoss_nichts_an() {
        let mut p = partie(Modus::Stoss50, &[1; 50]);
        assert!(!p.stoss(5));
        assert_eq!(p.punkte(), 50);
        p.zuruecknehmen();
        assert!(p.stoss(5));
        assert_eq!(p.punkte(), 54);
    }

    #[test]
    fn korrektur_rechnet_folgestaende_neu() {
        let mut p = partie(Modus::Stoss100, &[3, 4, 5]);
        assert!(p.korrigieren(1, -4));
        assert_eq!(p.verlauf(), [3, -1, 4]);
        assert!(!p.korrigieren(3, 1));
    }

    #[test]
    fn uebertrag_zaehlt_als_fuenfzig_stoesse() {
        let u = Uebertrag { punkte: 98, minus: 12 };
        let mut p = Partie::neu("A", "", Modus::ZweiMal50, Teil::Zwei, Some(u), 0);
        assert_eq!((p.gespielt(), p.prognose(), p.halbzeit()), (50, Some(196), Some(98)));
        p.stoss(-2);
        assert_eq!((p.gespielt(), p.punkte(), p.minus_summe()), (51, 96, 14));
        for _ in 0..49 {
            assert!(p.stoss(1));
        }
        assert!(p.vollstaendig());
    }

    #[test]
    fn tisch_eins_endet_nach_fuenfzig_prognose_auf_hundert() {
        let mut p = Partie::neu("A", "", Modus::ZweiMal50, Teil::Eins, None, 0);
        for _ in 0..50 {
            p.stoss(2);
        }
        assert!(p.vollstaendig());
        assert_eq!((p.prognose(), p.halbzeit()), (Some(200), Some(100)));
    }

    #[test]
    fn aufgabe_zaehlt_null() {
        let mut p = partie(Modus::Stoss50, &[5, 5]);
        p.status = Status::Aufgabe;
        assert_eq!((p.ergebnis(), p.punkte()), (0, 10));
    }

    #[test]
    fn tabelle_zeigt_zwei_stellen() {
        assert_eq!(tabellenwert(8, 3), "8");
        assert_eq!(tabellenwert(100, 2), "00");
        assert_eq!(tabellenwert(108, 6), "08");
        assert_eq!(tabellenwert(50, 0), "x");
        assert_eq!(tabellenwert(-3, -2), "-3");
    }
}
