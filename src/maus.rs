//! Blendet den Mauszeiger aus, solange die Maus ruht.

use eframe::egui::{Context, CursorIcon, Id, Pos2, Response, ViewportCommand};

/// Sekunden ohne Bewegung oder Klick
const RUHE: f64 = 3.0;

#[derive(Default)]
pub struct Maus {
    ort: Option<Pos2>,
    seit: f64,
    versteckt: bool,
}

impl Maus {
    /// Am Anfang eines Bildes aufrufen, damit Schaltflächen davon wissen.
    pub fn beobachten(&mut self, ctx: &Context) {
        let (zeit, ort, klick) =
            ctx.input(|i| (i.time, i.pointer.latest_pos(), i.pointer.any_down()));
        // Windows meldet manchmal Bewegungen auf der Stelle; nur ein neuer Ort zählt.
        if klick || (ort.is_some() && ort != self.ort) {
            self.ort = ort;
            self.seit = zeit;
        }
        let versteckt = zeit - self.seit >= RUHE;
        if versteckt != self.versteckt {
            self.versteckt = versteckt;
            // Wirkt auch, wenn die Maus seit dem Start noch nie bewegt wurde.
            ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!versteckt));
        }
        ctx.data_mut(|d| d.insert_temp(Id::unique("maus-ruht"), versteckt));
    }

    /// Am Ende eines Bildes aufrufen: Schaltflächen setzen eigene Zeigerformen.
    pub fn zeiger_setzen(&self, ctx: &Context) {
        if self.versteckt {
            ctx.set_cursor_icon(CursorIcon::None);
        } else {
            let rest = (self.seit + RUHE - ctx.input(|i| i.time)).max(0.0);
            ctx.request_repaint_after_secs(rest as f32 + 0.02);
        }
    }
}

/// Liegt ein sichtbarer Mauszeiger darüber?
pub fn darueber(antwort: &Response) -> bool {
    let ruht = antwort.ctx.data(|d| d.get_temp(Id::unique("maus-ruht")).unwrap_or(false));
    antwort.hovered() && !ruht
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, RawInput, pos2};

    #[test]
    fn zeiger_verschwindet_in_ruhe_und_kommt_zurueck() {
        let (ctx, mut maus) = (Context::default(), Maus::default());
        let mut bild = |zeit: f64, ort: Option<(f32, f32)>| {
            let events = ort.map(|(x, y)| Event::PointerMoved(pos2(x, y))).into_iter().collect();
            let eingabe = RawInput { time: Some(zeit), events, ..Default::default() };
            let mut aus = ctx.run_ui(eingabe, |ui| {
                maus.beobachten(ui.ctx());
                maus.zeiger_setzen(ui.ctx());
            });
            aus.textures_delta.clear();
            aus.platform_output.cursor_icon == CursorIcon::None
        };
        assert!(!bild(1.0, None));
        assert!(bild(3.1, None)); // auch ohne jede Bewegung seit dem Start
        assert!(!bild(5.0, Some((10.0, 10.0))));
        assert!(!bild(7.0, Some((20.0, 10.0))));
        assert!(!bild(9.0, Some((20.0, 10.0)))); // gemeldet, aber nicht bewegt
        assert!(bild(10.1, None));
        assert!(!bild(11.0, Some((21.0, 10.0))));
    }
}
