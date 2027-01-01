//! Programmstart am Desktop. Scheitert er, erfährt es der Benutzer: durch eine
//! Meldung und durch das Protokoll `start.log` im Datenordner.

use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;

use crate::{ansicht, app, plattform, speicher};

/// Erzwingt unter Windows OpenGL statt DirectX 12.
const OPENGL: &str = "--opengl";

static BEREIT: AtomicBool = AtomicBool::new(false);

pub fn starten() -> std::process::ExitCode {
    let hat = |name: &str| std::env::args().any(|a| a == name);
    let (fenster, opengl) = (hat("--fenster"), hat(OPENGL));
    let anzeige = if cfg!(windows) && !opengl { "DirectX 12" } else { "OpenGL" };
    // Der zweite Versuch mit OpenGL ergänzt das Protokoll des ersten.
    protokoll(&format!("Version {}, {anzeige}", env!("CARGO_PKG_VERSION")), !opengl);
    std::panic::set_hook(Box::new(|info| protokoll(&format!("Absturz: {info}"), false)));

    let fehler = match catch_unwind(AssertUnwindSafe(|| oeffnen(fenster, opengl))) {
        Ok(Ok(())) => return std::process::ExitCode::SUCCESS,
        Ok(Err(e)) => e.to_string(),
        Err(_) => "Das Programm ist abgestürzt.".to_owned(),
    };
    protokoll(&format!("Fehler: {fehler}"), false);

    // Ein Prozess darf nur eine Ereignisschleife anlegen, deshalb neu starten.
    if cfg!(windows) && !opengl && !BEREIT.load(Ordering::Relaxed) {
        let neu = std::env::current_exe().and_then(|exe| {
            std::process::Command::new(exe).args(std::env::args_os().skip(1)).arg(OPENGL).spawn()
        });
        match neu {
            Ok(_) => return std::process::ExitCode::SUCCESS,
            Err(e) => protokoll(&format!("Neustart mit OpenGL: {e}"), false),
        }
    }
    let ort = protokolldatei().map_or(String::new(), |p| format!("\n\nProtokoll: {}", p.display()));
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("BK-Scoreboard")
        .set_description(format!(
            "BK-Scoreboard musste beendet werden.\n\n{fehler}\n\nBeim Start hilft oft ein aktueller \
             Grafiktreiber.{ort}"
        ))
        .show();
    std::process::ExitCode::FAILURE
}

fn oeffnen(fenster: bool, opengl: bool) -> eframe::Result {
    let optionen = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BK-Scoreboard")
            .with_app_id("bk-scoreboard")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 480.0])
            .with_icon(egui::IconData::default())
            .with_fullscreen(!fenster),
        #[cfg(windows)]
        renderer: if opengl { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu },
        // Es gibt keine Farbverläufe, die das bräuchten.
        dithering: false,
        ..Default::default()
    };
    #[cfg(not(windows))]
    let _ = opengl;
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
            BEREIT.store(true, Ordering::Relaxed);
            protokoll("Anzeige bereit", false);
            ansicht::einrichten(&cc.egui_ctx);
            Ok(Box::new(app::App::neu(db, fehler, !fenster)))
        }),
    )
}

fn protokolldatei() -> Option<std::path::PathBuf> {
    Some(plattform::datenordner().ok()?.join("start.log"))
}

/// Ein nicht schreibbares Protokoll darf den Start nicht verhindern.
pub fn protokoll(text: &str, neu: bool) {
    eprintln!("{text}");
    let Some(pfad) = protokolldatei() else { return };
    if let Some(ordner) = pfad.parent() {
        let _ = std::fs::create_dir_all(ordner);
    }
    let mut datei = std::fs::OpenOptions::new();
    datei.create(true).write(true).append(!neu).truncate(neu);
    if let Ok(mut d) = datei.open(pfad) {
        let _ = writeln!(d, "{}  {text}", chrono::Local::now().format("%d.%m.%Y %H:%M:%S"));
    }
}
