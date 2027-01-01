//! Hält das Vollbild passend zum Bildschirm. winit stellt die Größe nur beim
//! Umschalten ein; bei Remote-Desktop ändert sich die Auflösung aber im Betrieb.

use eframe::egui::{Context, Vec2, ViewportCommand};

/// So lange darf die Größe abweichen, etwa während des Umschaltens.
const GEDULD: f64 = 1.0;
/// Danach wird für dieselben Maße nicht weiter versucht, damit nichts flackert.
const VERSUCHE: u32 = 3;

#[derive(Default)]
pub struct Waechter {
    masse: Option<[Vec2; 3]>,
    seit: f64,
    versuche: u32,
}

impl Waechter {
    /// Liefert `true`, wenn das Vollbild neu gesetzt werden muss. Maße in Pixeln.
    fn pruefen(&mut self, zeit: f64, bildschirm: Vec2, fenster: Vec2) -> bool {
        let passt = (bildschirm - fenster).abs().max_elem() <= 2.0;
        if passt {
            self.versuche = 0;
        }
        if passt || zeit - self.seit < GEDULD || self.versuche >= VERSUCHE {
            return false;
        }
        self.versuche += 1;
        self.seit = zeit;
        true
    }

    pub fn nachziehen(&mut self, ctx: &Context, vollbild: bool) {
        let (zeit, info) = ctx.input(|i| (i.time, i.viewport().clone()));
        let (Some(bildschirm), Some(fenster)) = (info.monitor_size, info.outer_rect) else {
            return;
        };
        let px = ctx.pixels_per_point();
        let (bildschirm, fenster) = (bildschirm * px, fenster.size() * px);
        let masse = [bildschirm, fenster, ctx.viewport_rect().size() * px].map(|v| v.round());
        if self.masse != Some(masse) {
            let bildschirm_neu = self.masse.is_none_or(|m| m[0] != masse[0]);
            if bildschirm_neu {
                self.versuche = 0;
            }
            self.masse = Some(masse);
            self.seit = zeit;
            let [b, f, i] = masse;
            crate::start::protokoll(
                &format!(
                    "Bildschirm {}x{}, Fenster {}x{}, Inhalt {}x{}, Skalierung {px}, Vollbild {vollbild}",
                    b.x, b.y, f.x, f.y, i.x, i.y
                ),
                false,
            );
        }
        if !cfg!(windows) || !vollbild || info.minimized == Some(true) {
            return;
        }
        if self.pruefen(zeit, bildschirm, fenster) {
            crate::start::protokoll("Vollbild wird angepasst", false);
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
        }
        // Die Änderung der Auflösung selbst löst kein neues Bild aus.
        let passt = (bildschirm - fenster).abs().max_elem() <= 2.0;
        ctx.request_repaint_after(std::time::Duration::from_secs(if passt { 3 } else { 1 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    #[test]
    fn groesse_wird_nachgezogen_ohne_endlos_zu_flackern() {
        let (klein, gross) = (vec2(1280.0, 800.0), vec2(1920.0, 1080.0));
        let mut w = Waechter::default();
        assert!(!w.pruefen(5.0, gross, gross));
        assert!(!w.pruefen(0.5, gross, klein)); // Umschalten läuft noch
        assert!(w.pruefen(2.0, gross, klein));
        assert!(!w.pruefen(2.1, gross, klein));
        assert!(w.pruefen(4.0, gross, klein));
        assert!(w.pruefen(6.0, gross, klein));
        assert!(!w.pruefen(8.0, gross, klein)); // aufgeben
        assert!(!w.pruefen(9.0, gross, gross));
        assert!(w.pruefen(11.0, klein, gross)); // neue Änderung
    }
}
