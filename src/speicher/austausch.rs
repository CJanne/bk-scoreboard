//! Export, Import und Zusammenführen der beiden Hälften einer 2-x-50-Partie.

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};

use super::{Ergebnis, Speicher};
use crate::spiel::{Modus, Partie, Status, Stoss, Teil};
use crate::statistik::gleicher_spieler;

const FORMAT: &str = "bk-scoreboard";

#[derive(Serialize, Deserialize)]
struct Datei {
    format: String,
    version: u32,
    partien: Vec<Partie>,
}

pub fn als_json(partien: &[Partie]) -> Ergebnis<String> {
    let partien = partien.iter().filter(|p| p.status != Status::Offen).cloned().collect();
    serde_json::to_string_pretty(&Datei { format: FORMAT.into(), version: 1, partien })
        .map_err(|e| e.to_string())
}

fn pruefen(p: &Partie) -> bool {
    let uebertrag_passt = p.uebertrag.is_some() == (p.teil == Teil::Zwei);
    let werte_passen = p.stoesse.iter().all(|s| (-9..=9).contains(&s.wert));
    let u_plausibel =
        p.uebertrag.is_none_or(|u| u.punkte.abs() <= 999 && (0..=999).contains(&u.minus));
    let teil_passt = p.teil == Teil::Ganz || p.modus == Modus::ZweiMal50;
    let id_gueltig = |id: &str| !id.is_empty() && !id.contains(char::is_whitespace);
    // Nur eine aus zwei Hälften vereinte Partie nennt eine Quelle, nämlich die erste Hälfte.
    let quellen_passen = match p.quellen.as_slice() {
        [] => true,
        [q] => id_gueltig(q) && *q != p.id && p.modus == Modus::ZweiMal50 && p.teil == Teil::Ganz,
        _ => false,
    };
    id_gueltig(&p.id)
        && quellen_passen
        && uebertrag_passt
        && werte_passen
        && u_plausibel
        && teil_passt
        && p.gespielt() <= p.letzter_stoss()
        && p.status != Status::Offen
}

#[derive(Debug, Default, PartialEq)]
pub struct ImportBericht {
    pub neu: usize,
    pub bekannt: usize,
    pub zusammengefuehrt: usize,
}

/// Ob `b` nachweislich eine Hälfte der vereinten Partie `ganz` ist. Nur dann darf der Import sie
/// ersetzen: Den IDs in einer fremden Datei allein ist nicht zu trauen.
fn ist_haelfte(b: &Partie, ganz: &Partie) -> bool {
    let werte = |s: &[Stoss]| s.iter().map(|s| s.wert).collect::<Vec<_>>();
    let Some((erste, zweite)) = ganz.stoesse.split_at_checked(50) else { return false };
    let stoesse_passen = match b.teil {
        Teil::Eins => ganz.quellen.contains(&b.id) && werte(&b.stoesse) == werte(erste),
        Teil::Zwei => {
            b.id == ganz.id
                && werte(&b.stoesse) == werte(zweite)
                && b.uebertrag
                    .is_some_and(|u| u.punkte == erste.iter().map(|s| s.wert).sum::<i32>())
        }
        Teil::Ganz => false,
    };
    !ganz.quellen.is_empty()
        && b.status != Status::Offen
        && gleicher_spieler(b, ganz)
        && stoesse_passen
}

pub fn importieren(db: &mut dyn Speicher, json: &str) -> Ergebnis<ImportBericht> {
    let datei: Datei =
        serde_json::from_str(json).map_err(|e| format!("Datei ist kein BK-Export: {e}"))?;
    if datei.format != FORMAT || datei.version != 1 {
        return Err("Datei ist kein BK-Export dieser Version".into());
    }
    if let Some(p) = datei.partien.iter().find(|p| !pruefen(p)) {
        return Err(format!("Partie von {} ist ungültig, nichts importiert", p.titel()));
    }
    let mut bestand = db.alle()?;
    let mut bericht = ImportBericht::default();
    let (mut weg, mut dazu) = (Vec::new(), Vec::<Partie>::new());
    for p in datei.partien {
        let bekannt = bestand.iter().find(|b| b.id == p.id || b.quellen.contains(&p.id));
        // Eine anderswo vereinte Partie ersetzt die hier gespeicherten Hälften.
        if bekannt.is_some_and(|b| !ist_haelfte(b, &p)) {
            bericht.bekannt += 1;
            continue;
        }
        let haelften: Vec<String> =
            bestand.iter().filter(|b| ist_haelfte(b, &p)).map(|b| b.id.clone()).collect();
        if haelften.is_empty() {
            bericht.neu += 1;
        } else {
            bericht.zusammengefuehrt += 1;
        }
        bestand.retain(|b| !haelften.contains(&b.id));
        dazu.retain(|b| !haelften.contains(&b.id));
        weg.extend(haelften);
        bestand.push(p.clone());
        dazu.push(p);
    }
    db.ersetzen(&weg, &dazu)?;
    bericht.zusammengefuehrt += zusammenfuehren(db)?;
    Ok(bericht)
}

fn passt(eins: &Partie, zwei: &Partie) -> bool {
    let tag = |p: &Partie| Local.timestamp_millis_opt(p.beginn).single().map(|t| t.date_naive());
    eins.teil == Teil::Eins
        && eins.status == Status::Beendet
        && zwei.teil == Teil::Zwei
        && zwei.status != Status::Offen
        && gleicher_spieler(eins, zwei)
        && tag(eins) == tag(zwei)
        && zwei
            .uebertrag
            .is_some_and(|u| u.punkte == eins.punkte() && u.minus == eins.minus_summe())
}

/// Vereint eindeutig zusammengehörige Hälften; mehrdeutige bleiben getrennt.
pub fn zusammenfuehren(db: &mut dyn Speicher) -> Ergebnis<usize> {
    let alle = db.alle()?;
    let mut anzahl = 0;
    for zwei in alle.iter().filter(|p| p.teil == Teil::Zwei) {
        let mut kandidaten = alle.iter().filter(|e| passt(e, zwei));
        let (Some(eins), None) = (kandidaten.next(), kandidaten.next()) else { continue };
        if alle.iter().filter(|z| passt(eins, z)).count() != 1 {
            continue;
        }
        let mut ganz = zwei.clone();
        ganz.teil = Teil::Ganz;
        ganz.uebertrag = None;
        ganz.beginn = eins.beginn;
        ganz.dauer_ms = eins.dauer_ms + zwei.dauer_ms;
        ganz.stoesse = eins.stoesse.clone();
        ganz.stoesse.extend(zwei.stoesse.iter().map(|s| {
            let mut s = *s;
            s.zeit_ms += eins.dauer_ms;
            s
        }));
        ganz.quellen = vec![eins.id.clone()];
        db.ersetzen(std::slice::from_ref(&eins.id), &[ganz])?;
        anzahl += 1;
    }
    Ok(anzahl)
}

pub fn datum(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map_or(String::new(), |t| t.format("%d.%m.%Y %H:%M").to_string())
}

/// CSV mit Semikolon und BOM, damit deutsches Excel Spalten und Umlaute richtig liest.
pub fn als_csv(partien: &[Partie]) -> String {
    let mut csv = String::from(
        "\u{feff}Datum;Name;Verein;Disziplin;Teil;Status;Ergebnis;Halbzeit;Minus;Dauer;Stöße\r\n",
    );
    for p in partien.iter().filter(|p| p.status != Status::Offen) {
        let teil = match p.teil {
            Teil::Ganz => "ganz",
            Teil::Eins => "Tisch 1",
            Teil::Zwei => "Tisch 2",
        };
        let status = match p.status {
            Status::Vorzeitig => "vorzeitig gewertet",
            Status::Aufgabe => "Aufgabe",
            _ => "beendet",
        };
        let stoesse: Vec<String> = p.stoesse.iter().map(|s| s.wert.to_string()).collect();
        let felder = [
            datum(p.beginn),
            zelle(&p.name),
            zelle(&p.verein),
            p.modus.name().into(),
            teil.into(),
            status.into(),
            p.ergebnis().to_string(),
            p.halbzeit().map_or(String::new(), |h| h.to_string()),
            p.minus_summe().to_string(),
            crate::spiel::zeit_text(p.dauer_ms),
            format!("\"{}\"", stoesse.join(" ")),
        ];
        csv.push_str(&felder.join(";"));
        csv.push_str("\r\n");
    }
    csv
}

/// Maskiert Anführungszeichen und verhindert, dass Excel einen Namen als Formel ausführt.
fn zelle(s: &str) -> String {
    let schutz = if s.starts_with(['=', '+', '-', '@']) { "'" } else { "" };
    format!("\"{schutz}{}\"", s.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speicher::sqlite::Sqlite;
    use crate::spiel::{Modus, Uebertrag};

    fn haelften() -> (Partie, Partie) {
        let mut eins = Partie::neu("A", "V", Modus::ZweiMal50, Teil::Eins, None, 1_000);
        (0..50).for_each(|i| assert!(eins.stoss(if i == 0 { -2 } else { 2 })));
        eins.dauer_ms = 1000;
        eins.status = Status::Beendet;
        let u = Uebertrag { punkte: eins.punkte(), minus: eins.minus_summe() };
        let mut zwei = Partie::neu("a", "V", Modus::ZweiMal50, Teil::Zwei, Some(u), 2_000);
        (0..50).for_each(|_| assert!(zwei.stoss(1)));
        zwei.dauer_ms = 500;
        zwei.status = Status::Beendet;
        (eins, zwei)
    }

    #[test]
    fn import_fuehrt_haelften_zusammen_und_ist_wiederholbar() {
        let (eins, zwei) = haelften();
        let mut db = Sqlite::im_speicher().unwrap();
        db.sichern(&zwei).unwrap();
        let export = als_json(std::slice::from_ref(&eins)).unwrap();
        let b = importieren(&mut db, &export).unwrap();
        assert_eq!(b, ImportBericht { neu: 1, bekannt: 0, zusammengefuehrt: 1 });
        let alle = db.alle().unwrap();
        assert_eq!(alle.len(), 1);
        assert_eq!((alle[0].teil, alle[0].punkte(), alle[0].stoesse.len()), (Teil::Ganz, 146, 100));
        assert_eq!((alle[0].minus_summe(), alle[0].dauer_ms), (2, 1500));
        let b = importieren(&mut db, &export).unwrap();
        assert_eq!(b, ImportBericht { neu: 0, bekannt: 1, zusammengefuehrt: 0 });

        // Rückweg: der PC von Tisch 1 bzw. Tisch 2 erhält die vollständige Partie.
        let ganz = als_json(&alle).unwrap();
        for haelfte in [eins, zwei] {
            let mut db = Sqlite::im_speicher().unwrap();
            db.sichern(&haelfte).unwrap();
            importieren(&mut db, &ganz).unwrap();
            assert_eq!(db.alle().unwrap(), alle);
        }
    }

    #[test]
    fn mehrdeutige_haelften_bleiben_getrennt() {
        let (eins, zwei) = haelften();
        let mut doppelt = eins.clone();
        doppelt.id = "anders".into();
        let mut db = Sqlite::im_speicher().unwrap();
        db.ersetzen(&[], &[eins, zwei, doppelt]).unwrap();
        assert_eq!(zusammenfuehren(&mut db).unwrap(), 0);
        assert_eq!(db.alle().unwrap().len(), 3);
    }

    #[test]
    fn import_loescht_keine_fremden_partien() {
        // Vereinte Partie, deren Quelle auf beliebige lokale Partien zeigt
        let (eins, zwei) = haelften();
        let mut db = Sqlite::im_speicher().unwrap();
        db.ersetzen(&[], &[eins.clone(), zwei.clone()]).unwrap();
        zusammenfuehren(&mut db).unwrap();
        let ganz = db.alle().unwrap().remove(0);

        let mut anderer = eins.clone();
        anderer.name = "B".into();
        let mut offen = eins.clone();
        offen.status = Status::Offen;
        let mut andere_stoesse = eins.clone();
        andere_stoesse.stoesse[7].wert = 5;
        let mut hundert = crate::spiel::tests::original();
        hundert.id = eins.id.clone();
        hundert.status = Status::Beendet;
        for opfer in [anderer, offen, andere_stoesse, hundert] {
            let mut db = Sqlite::im_speicher().unwrap();
            db.sichern(&opfer).unwrap();
            importieren(&mut db, &als_json(std::slice::from_ref(&ganz)).unwrap()).unwrap();
            assert!(db.alle().unwrap().contains(&opfer));
        }
        // Gleiche ID wie eine laufende zweite Hälfte: bleibt unangetastet.
        let mut laufend = zwei;
        laufend.status = Status::Offen;
        let mut db = Sqlite::im_speicher().unwrap();
        db.sichern(&laufend).unwrap();
        importieren(&mut db, &als_json(std::slice::from_ref(&ganz)).unwrap()).unwrap();
        assert_eq!(db.alle().unwrap(), [laufend]);

        // Unzulässige Quellenangaben werden ganz abgelehnt.
        for quellen in [vec!["a".into(), "b".into()], vec![String::new()], vec![ganz.id.clone()]] {
            let mut p = ganz.clone();
            p.quellen = quellen;
            assert!(importieren(&mut db, &als_json(&[p]).unwrap()).is_err());
        }
        let mut p = crate::spiel::tests::original();
        p.status = Status::Beendet;
        p.quellen = vec!["a".into()];
        assert!(importieren(&mut db, &als_json(&[p]).unwrap()).is_err());
    }

    #[test]
    fn ungueltiger_import_aendert_nichts() {
        let (eins, mut zwei) = haelften();
        zwei.uebertrag = None;
        let mut db = Sqlite::im_speicher().unwrap();
        assert!(importieren(&mut db, &als_json(&[eins, zwei]).unwrap()).is_err());
        assert!(importieren(&mut db, "{}").is_err());
        assert!(db.alle().unwrap().is_empty());
    }

    #[test]
    fn csv_maskiert_namen() {
        let (mut eins, _) = haelften();
        eins.name = "=1+1;\"x\"".into();
        let csv = als_csv(&[eins]);
        assert!(csv.contains(";\"'=1+1;\"\"x\"\"\";"));
        assert_eq!(csv.lines().count(), 2);
    }
}
