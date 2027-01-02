use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{Ergebnis, Speicher};
use crate::einstellungen::{Einstellungen, Tastenfeld};
use crate::spiel::{Modus, Partie, Status, Stoss, Teil, Uebertrag};
use crate::ton::Ton;

const SCHEMA: &str = "
CREATE TABLE spieler (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL,
    verein TEXT NOT NULL,
    UNIQUE (name, verein)
);
CREATE TABLE partie (
    id               TEXT PRIMARY KEY,
    spieler_id       INTEGER NOT NULL REFERENCES spieler (id),
    modus            TEXT NOT NULL,
    teil             TEXT NOT NULL,
    beginn           INTEGER NOT NULL,
    dauer_ms         INTEGER NOT NULL,
    uebertrag_punkte INTEGER,
    uebertrag_minus  INTEGER,
    ergebnis         INTEGER NOT NULL,
    minus            INTEGER NOT NULL,
    status           TEXT NOT NULL,
    quellen          TEXT NOT NULL
);
CREATE INDEX partie_spieler ON partie (spieler_id, beginn);
CREATE TABLE stoss (
    partie_id TEXT NOT NULL REFERENCES partie (id) ON DELETE CASCADE,
    nr        INTEGER NOT NULL,
    wert      INTEGER NOT NULL,
    zeit_ms   INTEGER NOT NULL,
    PRIMARY KEY (partie_id, nr)
) WITHOUT ROWID;
PRAGMA user_version = 1;
";

pub struct Sqlite {
    db: Connection,
}

fn text(e: impl std::fmt::Display) -> String {
    format!("Datenbank: {e}")
}

impl Sqlite {
    pub fn oeffnen(pfad: &Path) -> Ergebnis<Self> {
        if let Some(ordner) = pfad.parent() {
            std::fs::create_dir_all(ordner).map_err(text)?;
        }
        Self::einrichten(Connection::open(pfad).map_err(text)?)
    }

    #[cfg(test)]
    pub fn im_speicher() -> Ergebnis<Self> {
        Self::einrichten(Connection::open_in_memory().map_err(text)?)
    }

    fn einrichten(mut db: Connection) -> Ergebnis<Self> {
        db.execute_batch("PRAGMA foreign_keys = ON;").map_err(text)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(text)?;
        match version {
            0 => {
                let tx = db.transaction().map_err(text)?;
                tx.execute_batch(SCHEMA).map_err(text)?;
                tx.commit().map_err(text)?;
            }
            1 => {}
            v => return Err(format!("Datenbank stammt aus einer neueren Version (Schema {v})")),
        }
        // Nur eine Ergänzung: ältere Programmversionen können die Datenbank weiter öffnen.
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS einstellung (name TEXT PRIMARY KEY, wert INTEGER NOT NULL)",
        )
        .map_err(text)?;
        Ok(Self { db })
    }
}

fn schreiben(tx: &Transaction<'_>, p: &Partie) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO spieler (name, verein) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
        [&p.name, &p.verein],
    )?;
    let spieler: i64 = tx.query_row(
        "SELECT id FROM spieler WHERE name = ?1 AND verein = ?2",
        [&p.name, &p.verein],
        |r| r.get(0),
    )?;
    tx.execute("DELETE FROM partie WHERE id = ?1", [&p.id])?;
    tx.execute(
        "INSERT INTO partie VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            p.id,
            spieler,
            modus_text(p.modus),
            teil_text(p.teil),
            p.beginn,
            p.dauer_ms as i64,
            p.uebertrag.map(|u| u.punkte),
            p.uebertrag.map(|u| u.minus),
            p.ergebnis(),
            p.minus_summe(),
            status_text(p.status),
            p.quellen.join(" "),
        ],
    )?;
    let mut einfuegen = tx.prepare_cached("INSERT INTO stoss VALUES (?1,?2,?3,?4)")?;
    for (i, s) in p.stoesse.iter().enumerate() {
        let nr = (p.versatz() + i + 1) as i64;
        einfuegen.execute(params![p.id, nr, s.wert, s.zeit_ms as i64])?;
    }
    Ok(())
}

impl Speicher for Sqlite {
    fn sichern(&mut self, p: &Partie) -> Ergebnis<()> {
        self.ersetzen(&[], std::slice::from_ref(p))
    }

    fn ersetzen(&mut self, loeschen: &[String], sichern: &[Partie]) -> Ergebnis<()> {
        let tx = self.db.transaction().map_err(text)?;
        for id in loeschen {
            tx.execute("DELETE FROM partie WHERE id = ?1", [id]).map_err(text)?;
        }
        for p in sichern {
            schreiben(&tx, p).map_err(text)?;
        }
        tx.commit().map_err(text)
    }

    fn einstellungen(&self) -> Ergebnis<Einstellungen> {
        let wert = |name: &str, ersatz: u32| {
            self.db
                .query_row("SELECT wert FROM einstellung WHERE name = ?1", [name], |r| r.get(0))
                .optional()
                .map(|w| w.unwrap_or(ersatz))
                .map_err(text)
        };
        let e = Einstellungen::default();
        Ok(Einstellungen {
            blinken: wert("blinken", e.blinken)?,
            blink_ms: wert("blink_ms", e.blink_ms)?,
            tastenfeld: Tastenfeld::ALLE
                .get(wert("tastenfeld", 0)? as usize)
                .copied()
                .unwrap_or_default(),
            animation_s: wert("animation_s", e.animation_s)?,
            halbzeit_ton: Ton::ALLE
                .get(wert("halbzeit_ton", e.halbzeit_ton as u32)? as usize)
                .copied()
                .unwrap_or_default(),
        })
    }

    fn einstellungen_sichern(&mut self, e: Einstellungen) -> Ergebnis<()> {
        let tx = self.db.transaction().map_err(text)?;
        for (name, wert) in [
            ("blinken", e.blinken),
            ("blink_ms", e.blink_ms),
            ("tastenfeld", e.tastenfeld as u32),
            ("animation_s", e.animation_s),
            ("halbzeit_ton", e.halbzeit_ton as u32),
        ] {
            tx.execute("INSERT OR REPLACE INTO einstellung VALUES (?1, ?2)", params![name, wert])
                .map_err(text)?;
        }
        tx.commit().map_err(text)
    }

    fn alle(&self) -> Ergebnis<Vec<Partie>> {
        let lesen = || -> rusqlite::Result<Vec<Partie>> {
            let mut partien = self.db.prepare(
                "SELECT p.id, s.name, s.verein, p.modus, p.teil, p.beginn, p.dauer_ms,
                        p.uebertrag_punkte, p.uebertrag_minus, p.status, p.quellen
                 FROM partie p JOIN spieler s ON s.id = p.spieler_id ORDER BY p.beginn",
            )?;
            let mut stoesse = self
                .db
                .prepare("SELECT wert, zeit_ms FROM stoss WHERE partie_id = ?1 ORDER BY nr")?;
            let mut liste = partien
                .query_map([], |r| {
                    let punkte: Option<i32> = r.get(7)?;
                    let minus: Option<i32> = r.get(8)?;
                    Ok(Partie {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        verein: r.get(2)?,
                        modus: modus_aus(&r.get::<_, String>(3)?),
                        teil: teil_aus(&r.get::<_, String>(4)?),
                        beginn: r.get(5)?,
                        dauer_ms: r.get::<_, i64>(6)?.max(0) as u64,
                        uebertrag: punkte
                            .map(|punkte| Uebertrag { punkte, minus: minus.unwrap_or(0) }),
                        stoesse: Vec::new(),
                        status: status_aus(&r.get::<_, String>(9)?),
                        quellen: r
                            .get::<_, String>(10)?
                            .split_whitespace()
                            .map(str::to_owned)
                            .collect(),
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            for p in &mut liste {
                p.stoesse = stoesse
                    .query_map([&p.id], |r| {
                        Ok(Stoss { wert: r.get(0)?, zeit_ms: r.get::<_, i64>(1)?.max(0) as u64 })
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
            }
            Ok(liste)
        };
        lesen().map_err(text)
    }
}

// Lesbare Werte, damit sich die Datenbank auch mit anderen Werkzeugen auswerten lässt.

fn modus_text(m: Modus) -> &'static str {
    match m {
        Modus::Stoss50 => "50",
        Modus::Stoss100 => "100",
        Modus::ZweiMal50 => "2x50",
    }
}

fn modus_aus(s: &str) -> Modus {
    match s {
        "50" => Modus::Stoss50,
        "2x50" => Modus::ZweiMal50,
        _ => Modus::Stoss100,
    }
}

fn teil_text(t: Teil) -> &'static str {
    match t {
        Teil::Ganz => "ganz",
        Teil::Eins => "tisch1",
        Teil::Zwei => "tisch2",
    }
}

fn teil_aus(s: &str) -> Teil {
    match s {
        "tisch1" => Teil::Eins,
        "tisch2" => Teil::Zwei,
        _ => Teil::Ganz,
    }
}

fn status_text(s: Status) -> &'static str {
    match s {
        Status::Offen => "offen",
        Status::Beendet => "beendet",
        Status::Vorzeitig => "vorzeitig",
        Status::Aufgabe => "aufgabe",
    }
}

fn status_aus(s: &str) -> Status {
    match s {
        "beendet" => Status::Beendet,
        "vorzeitig" => Status::Vorzeitig,
        "aufgabe" => Status::Aufgabe,
        _ => Status::Offen,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spiel::tests::{original, partie};

    #[test]
    fn partie_uebersteht_neustart() {
        let pfad = std::env::temp_dir().join(format!("bk-{}.sqlite", uuid::Uuid::new_v4()));
        let mut zwei = Partie::neu(
            "Müller \"Mü\"",
            "O'Hara",
            Modus::ZweiMal50,
            Teil::Zwei,
            Some(Uebertrag { punkte: -3, minus: 9 }),
            5,
        );
        zwei.stoss(4);
        zwei.quellen = vec!["a".into(), "b".into()];
        let mut fertig = original();
        fertig.status = Status::Beendet;
        {
            let mut db = Sqlite::oeffnen(&pfad).unwrap();
            db.sichern(&fertig).unwrap();
            db.sichern(&zwei).unwrap();
            zwei.stoss(-1);
            db.sichern(&zwei).unwrap();
        }
        let db = Sqlite::oeffnen(&pfad).unwrap();
        assert_eq!(db.alle().unwrap(), [fertig, zwei]);
        drop(db);
        std::fs::remove_file(pfad).unwrap();
    }

    #[test]
    fn einstellungen_bleiben_und_alte_datenbank_wird_ergaenzt() {
        let pfad = std::env::temp_dir().join(format!("bk-{}.sqlite", uuid::Uuid::new_v4()));
        Connection::open(&pfad).unwrap().execute_batch(SCHEMA).unwrap(); // Stand v0.1.0
        let neu = Einstellungen {
            blinken: 5,
            blink_ms: 1200,
            tastenfeld: Tastenfeld::Aus,
            animation_s: 30,
            halbzeit_ton: Ton::Glocke,
        };
        {
            let mut db = Sqlite::oeffnen(&pfad).unwrap();
            assert_eq!(db.einstellungen().unwrap(), Einstellungen::default());
            db.einstellungen_sichern(neu).unwrap();
        }
        let db = Sqlite::oeffnen(&pfad).unwrap();
        assert_eq!(db.einstellungen().unwrap(), neu);
        drop(db);
        std::fs::remove_file(pfad).unwrap();
    }

    #[test]
    fn loeschen_entfernt_auch_stoesse() {
        let mut db = Sqlite::im_speicher().unwrap();
        let p = partie(Modus::Stoss50, &[1, 2]);
        db.sichern(&p).unwrap();
        db.loeschen(&p.id).unwrap();
        let n: i64 = db.db.query_row("SELECT count(*) FROM stoss", [], |r| r.get(0)).unwrap();
        assert_eq!((db.alle().unwrap().len(), n), (0, 0));
    }
}
