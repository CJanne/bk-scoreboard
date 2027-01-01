#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ansicht;
mod app;
mod bericht;
mod einstellungen;
mod plattform;
mod speicher;
mod spiel;
mod statistik;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    use eframe::egui;

    let fenster = std::env::args().any(|a| a == "--fenster");
    let optionen = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BK-Scoreboard")
            .with_app_id("bk-scoreboard")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 480.0])
            .with_icon(egui::IconData::default())
            .with_fullscreen(!fenster),
        ..Default::default()
    };
    let (db, fehler): (Box<dyn speicher::Speicher>, _) = match plattform::datenordner()
        .and_then(|o| speicher::sqlite::Sqlite::oeffnen(&o.join("bk-scoreboard.sqlite")))
    {
        Ok(db) => (Box::new(db), None),
        Err(e) => (Box::<speicher::Fluechtig>::default(), Some(e)),
    };
    eframe::run_native(
        "BK-Scoreboard",
        optionen,
        Box::new(|cc| {
            ansicht::einrichten(&cc.egui_ctx);
            Ok(Box::new(app::App::neu(db, fehler, !fenster)))
        }),
    )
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
