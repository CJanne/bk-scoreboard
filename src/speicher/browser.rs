use super::{Ergebnis, Speicher};
use crate::einstellungen::Einstellungen;
use crate::spiel::Partie;

const EINSTELLUNGEN: &str = "bk-scoreboard.einstellungen";
const PRAEFIX: &str = "bk-scoreboard.partie.";

pub struct Browser {
    ablage: web_sys::Storage,
}

impl Browser {
    pub fn oeffnen() -> Ergebnis<Self> {
        let ablage = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or("Der Browser erlaubt kein Speichern (localStorage gesperrt)")?;
        Ok(Self { ablage })
    }
}

impl Speicher for Browser {
    fn sichern(&mut self, p: &Partie) -> Ergebnis<()> {
        let json = serde_json::to_string(p).map_err(|e| e.to_string())?;
        self.ablage
            .set_item(&format!("{PRAEFIX}{}", p.id), &json)
            .map_err(|_| "Browser-Speicher ist voll oder gesperrt".to_owned())
    }

    fn ersetzen(&mut self, loeschen: &[String], sichern: &[Partie]) -> Ergebnis<()> {
        // Erst sichern, dann löschen: schlägt das Sichern fehl, bleibt alles Alte erhalten.
        for p in sichern {
            self.sichern(p)?;
        }
        for id in loeschen.iter().filter(|id| !sichern.iter().any(|p| &p.id == *id)) {
            self.ablage
                .remove_item(&format!("{PRAEFIX}{id}"))
                .map_err(|_| "Löschen im Browser-Speicher fehlgeschlagen".to_owned())?;
        }
        Ok(())
    }

    fn einstellungen(&self) -> Ergebnis<Einstellungen> {
        let json = self
            .ablage
            .get_item(EINSTELLUNGEN)
            .map_err(|_| "Browser-Speicher nicht lesbar".to_owned())?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    fn einstellungen_sichern(&mut self, e: Einstellungen) -> Ergebnis<()> {
        let json = serde_json::to_string(&e).map_err(|e| e.to_string())?;
        self.ablage
            .set_item(EINSTELLUNGEN, &json)
            .map_err(|_| "Browser-Speicher ist voll oder gesperrt".to_owned())
    }

    fn alle(&self) -> Ergebnis<Vec<Partie>> {
        let fehler = |_| "Browser-Speicher nicht lesbar".to_owned();
        let mut liste = Vec::new();
        for i in 0..self.ablage.length().map_err(fehler)? {
            let Some(key) = self.ablage.key(i).map_err(fehler)? else { continue };
            if !key.starts_with(PRAEFIX) {
                continue;
            }
            if let Some(json) = self.ablage.get_item(&key).map_err(fehler)? {
                liste.push(
                    serde_json::from_str::<Partie>(&json)
                        .map_err(|e| format!("Gespeicherte Partie ist beschädigt: {e}"))?,
                );
            }
        }
        liste.sort_by_key(|p| p.beginn);
        Ok(liste)
    }
}
