//! Auswertung einer Partie und aller Partien eines Spielers.

use crate::spiel::{Modus, Partie, Status, Teil};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Serie {
    pub von: usize,
    pub bis: usize,
    pub punkte: i32,
}

/// Bezieht sich auf die einzeln erfassten Stöße; ein Übertrag fehlt darin.
#[derive(Clone, Debug, Default)]
pub struct Auswertung {
    /// Index = Stoßwert 1..=9 (Index 0 bleibt leer)
    pub treffer: [usize; 10],
    pub leer: usize,
    pub minus: usize,
    pub stoesse: usize,
    pub schnitt: f64,
    /// Zehnerserien entsprechend den Tabellenzeilen
    pub serien: Vec<Serie>,
    pub haelften: [Option<i32>; 2],
    pub ohne_leer: usize,
    pub leer_am_stueck: usize,
    pub sekunden_je_stoss: Option<f64>,
}

impl Auswertung {
    pub fn neu(p: &Partie) -> Self {
        let mut a = Self { stoesse: p.stoesse.len(), ..Default::default() };
        let (mut ohne, mut leer) = (0, 0);
        for s in &p.stoesse {
            match s.wert {
                0 => a.leer += 1,
                w if w < 0 => a.minus += 1,
                w => a.treffer[w.clamp(1, 9) as usize] += 1,
            }
            if s.wert == 0 {
                leer += 1;
                ohne = 0;
            } else {
                ohne += 1;
                leer = 0;
            }
            a.ohne_leer = a.ohne_leer.max(ohne);
            a.leer_am_stueck = a.leer_am_stueck.max(leer);
        }
        if a.stoesse > 0 {
            a.schnitt = p.stoesse.iter().map(|s| f64::from(s.wert)).sum::<f64>() / a.stoesse as f64;
            if p.dauer_ms > 0 {
                a.sekunden_je_stoss = Some(p.dauer_ms as f64 / 1000.0 / a.stoesse as f64);
            }
        }
        a.serien = p
            .stoesse
            .as_chunks::<10>()
            .0
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let von = p.versatz() + i * 10 + 1;
                Serie { von, bis: von + 9, punkte: c.iter().map(|s| s.wert).sum() }
            })
            .collect();
        a.haelften[0] = p.halbzeit();
        if p.teil != Teil::Eins && p.gespielt() == p.modus.stoesse() {
            a.haelften[1] = p.halbzeit().map(|h| p.punkte() - h);
        }
        a
    }

    pub fn beste(&self) -> Option<Serie> {
        self.serien.iter().copied().reduce(|a, b| if b.punkte > a.punkte { b } else { a })
    }

    pub fn schwaechste(&self) -> Option<Serie> {
        self.serien.iter().copied().reduce(|a, b| if b.punkte < a.punkte { b } else { a })
    }

    /// Spalten der Spielanalyse; 7er bis 9er nur, wenn sie vorkamen.
    pub fn spalten(&self) -> Vec<(String, usize)> {
        let mut v: Vec<_> = (1..=9)
            .filter(|i| *i <= 6 || self.treffer[*i] > 0)
            .map(|i| (format!("{i}er"), self.treffer[i]))
            .collect();
        v.push(("Leer".into(), self.leer));
        v.push(("Minus".into(), self.minus));
        v
    }

    /// Beschriftete Kennzahlen für Bildschirm und Bericht.
    pub fn kennzahlen(&self) -> Vec<(&'static str, String)> {
        let serie = |s: Option<Serie>| {
            s.map_or("–".into(), |s| format!("{} ({}–{})", s.punkte, s.von, s.bis))
        };
        let haelften = match self.haelften {
            [Some(a), Some(b)] => format!("{a} / {b}"),
            [Some(a), None] => format!("{a} / –"),
            _ => "–".into(),
        };
        vec![
            ("Schnitt je Stoß", komma(self.schnitt, 2)),
            ("1. / 2. Hälfte", haelften),
            ("Beste Zehnerserie", serie(self.beste())),
            ("Schwächste Zehnerserie", serie(self.schwaechste())),
            ("Längste Serie ohne Leerstoß", self.ohne_leer.to_string()),
            ("Meiste Leerstöße in Folge", self.leer_am_stueck.to_string()),
            (
                "Zeit je Stoß",
                self.sekunden_je_stoss.map_or("–".into(), |s| format!("{} s", komma(s, 1))),
            ),
        ]
    }
}

pub fn komma(x: f64, stellen: usize) -> String {
    format!("{x:.stellen$}").replace('.', ",")
}

/// Eine Partie zählt für Rangliste und GD, wenn sie abgeschlossen und kein erster Teil ist.
pub fn zaehlt(p: &Partie) -> bool {
    p.status != Status::Offen && p.teil != Teil::Eins
}

#[derive(Clone, Debug)]
pub struct SpielerStatistik {
    pub name: String,
    pub verein: String,
    pub partien: usize,
    pub gd: f64,
    pub bestleistung: i32,
    pub minus_schnitt: f64,
    /// Ergebnisse in zeitlicher Reihenfolge
    pub ergebnisse: Vec<i32>,
    /// Summierte Spielanalyse aller einzeln erfassten Stöße
    pub gesamt: Auswertung,
}

/// Rangliste einer Disziplin: nach GD, bei Gleichstand nach höchstem Einzelergebnis (§ 3 (7)).
pub fn rangliste(partien: &[Partie], modus: Modus) -> Vec<SpielerStatistik> {
    let mut gruppen: Vec<Vec<&Partie>> = Vec::new();
    for p in partien.iter().filter(|p| p.modus == modus && zaehlt(p)) {
        match gruppen.iter_mut().find(|g| gleicher_spieler(g[0], p)) {
            Some(g) => g.push(p),
            None => gruppen.push(vec![p]),
        }
    }
    let mut liste: Vec<_> = gruppen
        .into_iter()
        .map(|mut g| {
            g.sort_by_key(|p| p.beginn);
            let n = g.len() as f64;
            let ergebnisse: Vec<i32> = g.iter().map(|p| p.ergebnis()).collect();
            let mut gesamt = Auswertung::default();
            for a in g.iter().map(|p| Auswertung::neu(p)) {
                for (ziel, x) in gesamt.treffer.iter_mut().zip(a.treffer) {
                    *ziel += x;
                }
                gesamt.leer += a.leer;
                gesamt.minus += a.minus;
                gesamt.stoesse += a.stoesse;
            }
            SpielerStatistik {
                name: g[0].name.clone(),
                verein: g[0].verein.clone(),
                partien: g.len(),
                gd: ergebnisse.iter().map(|e| f64::from(*e)).sum::<f64>() / n,
                bestleistung: ergebnisse.iter().copied().max().unwrap_or(0),
                minus_schnitt: g.iter().map(|p| f64::from(p.minus_summe())).sum::<f64>() / n,
                ergebnisse,
                gesamt,
            }
        })
        .collect();
    liste.sort_by(|a, b| b.gd.total_cmp(&a.gd).then(b.bestleistung.cmp(&a.bestleistung)));
    liste
}

pub fn gleicher_spieler(a: &Partie, b: &Partie) -> bool {
    a.name.to_lowercase() == b.name.to_lowercase()
        && a.verein.to_lowercase() == b.verein.to_lowercase()
}

/// Bekannte Spieler (Name, Verein), zuletzt aktive zuerst.
pub fn bekannte_spieler(partien: &[Partie]) -> Vec<(String, String)> {
    let mut sortiert: Vec<&Partie> = partien.iter().collect();
    sortiert.sort_by_key(|p| std::cmp::Reverse(p.beginn));
    let mut liste: Vec<&Partie> = Vec::new();
    for p in sortiert {
        if !liste.iter().any(|q| gleicher_spieler(p, q)) {
            liste.push(p);
        }
    }
    liste.into_iter().map(|p| (p.name.clone(), p.verein.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spiel::tests::{original, partie};

    #[test]
    fn spielanalyse_wie_im_original() {
        let a = Auswertung::neu(&original());
        assert_eq!(a.treffer[1..=6], [21, 15, 14, 14, 9, 0]);
        assert_eq!((a.leer, a.minus, a.stoesse), (21, 6, 100));
        assert_eq!(a.spalten().len(), 8);
    }

    #[test]
    fn serien_und_haelften() {
        let mut w = vec![1; 25];
        w.extend([2; 25]);
        w[3] = 0;
        let a = Auswertung::neu(&partie(Modus::Stoss50, &w));
        assert_eq!(a.haelften, [Some(24), Some(50)]);
        assert_eq!(a.beste().unwrap(), Serie { von: 31, bis: 40, punkte: 20 });
        assert_eq!(a.schwaechste().unwrap().punkte, 9);
        assert_eq!((a.ohne_leer, a.leer_am_stueck), (46, 1));
        assert_eq!(a.sekunden_je_stoss, Some(20.0));
    }

    #[test]
    fn rangliste_nach_gd_ohne_offene_und_teil_eins() {
        let fertig = |name: &str, werte: &[i32]| {
            let mut p = partie(Modus::Stoss50, werte);
            p.name = name.into();
            p.status = Status::Beendet;
            p
        };
        let mut offen = fertig("B", &[9; 50]);
        offen.status = Status::Offen;
        let mut teil = fertig("B", &[9; 50]);
        teil.teil = Teil::Eins;
        let alle =
            [fertig("A", &[1; 50]), fertig("B", &[2; 50]), fertig("a", &[2; 50]), offen, teil];
        let r = rangliste(&alle, Modus::Stoss50);
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].name.as_str(), r[0].gd, r[0].partien), ("B", 100.0, 1));
        assert_eq!((r[1].gd, r[1].partien, r[1].bestleistung), (75.0, 2, 100));
    }
}
