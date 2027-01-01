//! Dateien und Drucken: Desktop und Browser unterscheiden sich nur hier.

use std::cell::RefCell;
use std::rc::Rc;

/// Inhalt einer gewählten Importdatei; im Browser trifft er erst später ein.
pub type Postfach = Rc<RefCell<Option<Result<String, String>>>>;

pub fn dateiname(titel: &str) -> String {
    titel.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect()
}

#[cfg(not(target_arch = "wasm32"))]
mod umsetzung {
    use std::path::PathBuf;

    use super::Postfach;

    /// Am Desktop entscheidet erst die erste Berührung.
    pub fn touchgeraet() -> bool {
        false
    }

    pub fn datenordner() -> Result<PathBuf, String> {
        directories::ProjectDirs::from("", "", "BK-Scoreboard")
            .map(|d| d.data_dir().to_owned())
            .ok_or_else(|| "Kein Benutzerordner gefunden".to_owned())
    }

    /// `Ok(None)`: vom Benutzer abgebrochen.
    pub fn datei_sichern(name: &str, inhalt: &str) -> Result<Option<String>, String> {
        let Some(pfad) = rfd::FileDialog::new().set_file_name(name).save_file() else {
            return Ok(None);
        };
        std::fs::write(&pfad, inhalt).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
        Ok(Some(format!("Gespeichert: {}", pfad.display())))
    }

    pub fn bericht_oeffnen(name: &str, html: &str) -> Result<String, String> {
        let ordner = datenordner()?.join("Berichte");
        std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
        let pfad = ordner.join(name);
        std::fs::write(&pfad, html).map_err(|e| e.to_string())?;
        open::that_detached(&pfad).map_err(|e| format!("Kein Browser gefunden: {e}"))?;
        Ok(format!("Bericht im Browser geöffnet: {}", pfad.display()))
    }

    pub fn datei_waehlen(postfach: &Postfach, _ctx: &eframe::egui::Context) {
        if let Some(pfad) = rfd::FileDialog::new().add_filter("BK-Export", &["json"]).pick_file() {
            let inhalt =
                std::fs::read_to_string(pfad).map_err(|e| format!("Datei nicht lesbar: {e}"));
            *postfach.borrow_mut() = Some(inhalt);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod umsetzung {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    use super::Postfach;

    fn js(_: JsValue) -> String {
        "Der Browser hat den Vorgang abgelehnt".to_owned()
    }

    fn fenster() -> Result<web_sys::Window, String> {
        web_sys::window().ok_or_else(|| "Kein Fenster".to_owned())
    }

    pub fn touchgeraet() -> bool {
        fenster()
            .ok()
            .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
            .is_some_and(|m| m.matches())
    }

    fn blob_url(inhalt: &str, mime: &str) -> Result<String, String> {
        let teile = js_sys::Array::of1(&JsValue::from_str(inhalt));
        let art = web_sys::BlobPropertyBag::new();
        art.set_type(mime);
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&teile, &art).map_err(js)?;
        web_sys::Url::create_object_url_with_blob(&blob).map_err(js)
    }

    fn element<T: JsCast>(name: &str) -> Result<T, String> {
        fenster()?
            .document()
            .ok_or("Kein Dokument")?
            .create_element(name)
            .map_err(js)?
            .dyn_into()
            .map_err(|_| "Unerwartetes Element".to_owned())
    }

    pub fn datei_sichern(name: &str, inhalt: &str) -> Result<Option<String>, String> {
        let a: web_sys::HtmlAnchorElement = element("a")?;
        a.set_href(&blob_url(inhalt, "application/octet-stream")?);
        a.set_download(name);
        a.click();
        Ok(Some(format!("Heruntergeladen: {name}")))
    }

    pub fn bericht_oeffnen(name: &str, html: &str) -> Result<String, String> {
        let url = blob_url(html, "text/html;charset=utf-8")?;
        match fenster()?.open_with_url_and_target(&url, "_blank") {
            Ok(Some(_)) => Ok("Bericht in neuem Tab geöffnet".to_owned()),
            // Popup gesperrt: als Datei anbieten.
            _ => datei_sichern(name, html).map(|m| m.unwrap_or_default()),
        }
    }

    pub fn datei_waehlen(postfach: &Postfach, ctx: &eframe::egui::Context) {
        let Ok(eingabe) = element::<web_sys::HtmlInputElement>("input") else { return };
        eingabe.set_type("file");
        eingabe.set_accept(".json");
        let (postfach, ctx, quelle) = (postfach.clone(), ctx.clone(), eingabe.clone());
        let gewaehlt = Closure::once_into_js(move || {
            let Some(datei) = quelle.files().and_then(|f| f.get(0)) else { return };
            wasm_bindgen_futures::spawn_local(async move {
                let text = wasm_bindgen_futures::JsFuture::from(datei.text()).await;
                let text = text
                    .ok()
                    .and_then(|t| t.as_string())
                    .ok_or_else(|| "Datei nicht lesbar".to_owned());
                *postfach.borrow_mut() = Some(text);
                ctx.request_repaint();
            });
        });
        eingabe.set_onchange(Some(gewaehlt.unchecked_ref()));
        eingabe.click();
    }
}

pub use umsetzung::*;
