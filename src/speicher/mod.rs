//! Ablage der Partien: nativ in SQLite, im Browser im localStorage.

pub mod austausch;
#[cfg(target_arch = "wasm32")]
pub mod browser;
#[cfg(not(target_arch = "wasm32"))]
pub mod sqlite;

use crate::einstellungen::Einstellungen;
use crate::spiel::Partie;

pub type Ergebnis<T> = Result<T, String>;

pub trait Speicher {
    /// Legt die Partie an oder ersetzt sie.
    fn sichern(&mut self, p: &Partie) -> Ergebnis<()>;
    fn alle(&self) -> Ergebnis<Vec<Partie>>;
    /// Löscht und sichert in einem Schritt (beim Zusammenführen darf nichts verloren gehen).
    fn ersetzen(&mut self, loeschen: &[String], sichern: &[Partie]) -> Ergebnis<()>;

    fn einstellungen(&self) -> Ergebnis<Einstellungen>;
    fn einstellungen_sichern(&mut self, e: Einstellungen) -> Ergebnis<()>;

    fn loeschen(&mut self, id: &str) -> Ergebnis<()> {
        self.ersetzen(&[id.to_owned()], &[])
    }
}

/// Nur im Arbeitsspeicher: Notbetrieb, wenn sich die Datenbank nicht öffnen lässt.
#[derive(Default)]
pub struct Fluechtig(Vec<Partie>, Einstellungen);

impl Speicher for Fluechtig {
    fn sichern(&mut self, p: &Partie) -> Ergebnis<()> {
        self.ersetzen(&[], std::slice::from_ref(p))
    }

    fn alle(&self) -> Ergebnis<Vec<Partie>> {
        Ok(self.0.clone())
    }

    fn ersetzen(&mut self, loeschen: &[String], sichern: &[Partie]) -> Ergebnis<()> {
        self.0.retain(|p| !loeschen.contains(&p.id) && !sichern.iter().any(|s| s.id == p.id));
        self.0.extend_from_slice(sichern);
        Ok(())
    }

    fn einstellungen(&self) -> Ergebnis<Einstellungen> {
        Ok(self.1)
    }

    fn einstellungen_sichern(&mut self, e: Einstellungen) -> Ergebnis<()> {
        self.1 = e;
        Ok(())
    }
}
