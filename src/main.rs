#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ansicht;
mod app;
mod bericht;
mod einstellungen;
mod kegelspiel;
mod maus;
mod plattform;
mod speicher;
mod spiel;
#[cfg(not(target_arch = "wasm32"))]
mod start;
mod statistik;
mod ton;
#[cfg(not(target_arch = "wasm32"))]
mod vollbild;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    start::starten()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;

    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("tafel"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("canvas #tafel fehlt");
        let (db, fehler): (Box<dyn speicher::Speicher>, _) =
            match speicher::browser::Browser::oeffnen() {
                Ok(db) => (Box::new(db), None),
                Err(e) => (Box::<speicher::Fluechtig>::default(), Some(e)),
            };
        let start = eframe::WebRunner::new()
            .start(
                canvas.clone(),
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    ansicht::einrichten(&cc.egui_ctx);
                    Ok(Box::new(app::App::neu(db, fehler, false)))
                }),
            )
            .await;
        if start.is_ok() {
            let _ = canvas.focus();
        }
    });
}
