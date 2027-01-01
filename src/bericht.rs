//! Druckbarer Partiebericht als eigenständige HTML-Datei.

use std::fmt::Write;

use crate::speicher::austausch::datum;
use crate::spiel::{Partie, Status, Teil, tabellenwert, zeit_text};
use crate::statistik::Auswertung;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Hinweis, wenn Ergebnis oder Analyse nicht die ganze Partie abbilden.
pub fn hinweis(p: &Partie) -> Option<String> {
    let mut teile = Vec::new();
    match p.status {
        Status::Vorzeitig => {
            teile.push(format!("vorzeitig beendet nach {} Stoß, erzieltes Ergebnis", p.gespielt()));
        }
        Status::Aufgabe => teile.push("aufgegeben, 0 Punkte gewertet".into()),
        _ => {}
    }
    match p.teil {
        Teil::Eins => teile.push("nur 1. Hälfte (Tisch 1)".into()),
        Teil::Zwei => teile.push("Analyse nur 2. Hälfte (Tisch 2)".into()),
        Teil::Ganz => {}
    }
    (!teile.is_empty()).then(|| teile.join(" · "))
}

pub fn html(p: &Partie) -> String {
    let a = Auswertung::neu(p);
    let mut h = String::new();
    let titel = esc(&p.titel());
    let _ = write!(
        h,
        "<!DOCTYPE html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>{titel} – {}</title><style>{CSS}</style></head><body>
<header><h1>{titel}</h1><p>Billardkegeln · {} · {}</p></header>",
        p.ergebnis(),
        p.modus.name(),
        datum(p.beginn),
    );
    if let Some(t) = hinweis(p) {
        let _ = write!(h, "<p class=\"hinweis\">{}</p>", esc(&t));
    }
    let _ = write!(
        h,
        "<section class=\"gross\"><div><b>{}</b>Halbzeit</div><div class=\"erg\"><b>{}</b>Ergebnis</div><div><b class=\"rot\">{}</b>Minus</div><div><b>{}</b>Spielzeit</div></section>",
        p.halbzeit().map_or("–".into(), |x| x.to_string()),
        p.ergebnis(),
        p.minus_summe(),
        zeit_text(p.dauer_ms),
    );
    h.push_str("<h2>Spielanalyse</h2><table class=\"analyse\"><tr>");
    let spalten = a.spalten();
    for (name, _) in &spalten {
        let _ = write!(h, "<th>{name}</th>");
    }
    h.push_str("</tr><tr>");
    for (_, n) in &spalten {
        let _ = write!(h, "<td>{n}</td>");
    }
    h.push_str("</tr></table><table class=\"kennzahlen\">");
    for (name, wert) in a.kennzahlen() {
        let _ = write!(h, "<tr><th>{name}</th><td>{wert}</td></tr>");
    }
    h.push_str("</table><h2>Punktestand und Prognose</h2>");
    h.push_str(&diagramm(p));
    h.push_str("<h2>Stoßtabelle (laufender Stand)</h2><table class=\"tafel\">");
    let verlauf = p.verlauf();
    for zeile in 0..p.letzter_stoss().div_ceil(10) {
        let erster = zeile * 10 + 1;
        let _ = write!(h, "<tr><th>{erster}–{}</th>", erster + 9);
        for nr in erster..erster + 10 {
            let index = nr.checked_sub(p.versatz() + 1).filter(|i| *i < p.stoesse.len());
            match index {
                Some(i) => {
                    let w = p.stoesse[i].wert;
                    let rot = if w < 0 { " class=\"rot\"" } else { "" };
                    let _ = write!(h, "<td{rot}>{}</td>", tabellenwert(verlauf[i], w));
                }
                None => h.push_str("<td></td>"),
            }
        }
        h.push_str("</tr>");
    }
    h.push_str("</table><button onclick=\"print()\">Drucken</button></body></html>");
    h
}

fn diagramm(p: &Partie) -> String {
    let (verlauf, prognosen) = (p.verlauf(), p.prognosen());
    if verlauf.len() < 2 {
        return "<p>Zu wenige Stöße für ein Diagramm.</p>".into();
    }
    let ab = p.versatz();
    // Die ersten Prognosen springen stark und würden die Skala verzerren.
    let prog: Vec<(usize, i32)> = prognosen
        .iter()
        .enumerate()
        .map(|(i, y)| (ab + i + 1, *y))
        .filter(|(x, _)| *x >= 10)
        .collect();
    let stand: Vec<(usize, i32)> =
        verlauf.iter().enumerate().map(|(i, y)| (ab + i + 1, *y)).collect();
    let werte = || stand.iter().chain(&prog).map(|(_, y)| *y);
    let (min, max) = (werte().min().unwrap_or(0).min(0), werte().max().unwrap_or(1).max(1));
    let x = |n: usize| 50.0 + 600.0 * (n - ab) as f64 / (p.letzter_stoss() - ab) as f64;
    let y = |w: i32| 190.0 - 170.0 * f64::from(w - min) / f64::from(max - min);
    let pfad = |punkte: &[(usize, i32)]| {
        punkte
            .iter()
            .map(|(n, w)| format!("{:.1},{:.1}", x(*n), y(*w)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut s = String::from("<svg viewBox=\"0 0 720 215\" role=\"img\" aria-label=\"Verlauf\">");
    for w in [min, (min + max) / 2, max] {
        let _ = write!(
            s,
            "<line x1=\"50\" x2=\"650\" y1=\"{0:.1}\" y2=\"{0:.1}\" stroke=\"#ddd\"/><text x=\"44\" y=\"{1:.1}\" text-anchor=\"end\">{w}</text>",
            y(w),
            y(w) + 4.0
        );
    }
    for n in (ab..=p.letzter_stoss()).step_by(10) {
        let _ = write!(s, "<text x=\"{:.1}\" y=\"208\" text-anchor=\"middle\">{n}</text>", x(n));
    }
    let _ = write!(
        s,
        "<polyline points=\"{}\" fill=\"none\" stroke=\"#c98500\" stroke-width=\"2\" stroke-dasharray=\"5 3\"/><polyline points=\"{}\" fill=\"none\" stroke=\"#14563f\" stroke-width=\"2.5\"/></svg><p class=\"legende\"><span style=\"color:#14563f\">━ Punktestand</span> <span style=\"color:#9a6600\">╌ Prognose (ab Stoß 10)</span></p>",
        pfad(&prog),
        pfad(&stand)
    );
    s
}

const CSS: &str = "body{font:15px/1.4 'Barlow Condensed','Arial Narrow',Arial,sans-serif;max-width:760px;margin:24px auto;padding:0 16px;color:#14120e}
h1{margin:0;font-size:30px}h2{font-size:17px;margin:22px 0 6px}header p{margin:2px 0 14px;color:#555}
.hinweis{background:#f6e27a;padding:6px 10px}.rot{color:#c4161c}
.gross{display:flex;gap:10px}.gross div{flex:1;border:1px solid #bbb;padding:8px;text-align:center;color:#555}
.gross b{display:block;font-size:34px;line-height:1.1;color:#14120e}.gross .erg b{font-size:46px;line-height:.82}.gross b.rot{color:#c4161c}
table{border-collapse:collapse;width:100%}td,th{border:1px solid #ccc;padding:3px 6px;text-align:center;font-weight:500}th{color:#555;background:#f4f2ea}
.kennzahlen{margin-top:10px}.kennzahlen th{text-align:left;width:55%}.legende span{margin-right:18px}svg{width:100%}svg text{font-size:11px;fill:#555}
button{margin:20px 0;padding:8px 18px;font:inherit}
@media print{button{display:none}body{margin:0;max-width:none}*{print-color-adjust:exact;-webkit-print-color-adjust:exact}tr,svg{break-inside:avoid}}";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spiel::{Modus, Uebertrag, tests::original};

    #[test]
    fn bericht_maskiert_namen_und_nennt_ergebnis() {
        let mut p = original();
        p.name = "<script>alert(1)</script>".into();
        let h = html(&p);
        assert!(!h.contains("<script>"));
        assert!(h.contains("<b>175</b>Ergebnis"));
    }

    #[test]
    fn bericht_mit_uebertrag_und_ohne_stoesse() {
        let u = Uebertrag { punkte: 98, minus: 1 };
        let mut p = Partie::neu("A", "", Modus::ZweiMal50, Teil::Zwei, Some(u), 0);
        html(&p);
        (0..50).for_each(|_| assert!(p.stoss(2)));
        assert!(html(&p).contains("nur 2. Hälfte"));
    }
}
