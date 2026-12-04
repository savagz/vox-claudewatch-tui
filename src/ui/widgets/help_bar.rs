use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding, Paragraph, Wrap},
};

use crate::app::App;
use crate::i18n::{self, Key};
use crate::theme::Theme;
use crate::ui::tabs::Tab;

/// Filas y columnas que ocupa el marco (borde + margen interior horizontal):
/// `height_for` y `render` tienen que descontar lo mismo para no cortar atajos.
const FRAME_ROWS: u16 = 2;
const FRAME_COLS: u16 = 4;

/// Marco de la barra: mismo borde que los paneles del tablero, para que no
/// quede pegada al recuadro principal, con un espacio de margen a cada lado.
/// Con un aviso activo el borde toma el color de su estado.
fn frame_block<'a>(theme: &Theme, border: Color) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(theme.style_for_color(border))
        .padding(Padding::horizontal(1))
        .style(theme.base_style())
}

/// Barra inferior: teclas grabadas como capuchones, contextuales según la
/// sección activa. Un aviso reciente ocupa la barra hasta la próxima tecla.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let lang = app.lang;

    if let Some((message, status)) = &app.toast {
        let line = Line::from(vec![
            Span::styled(i18n::t(lang, Key::HbNotice), theme.plate_style(theme.color_for(*status))),
            Span::styled(format!(" {message}"), theme.style_for(*status)),
        ]);
        let block = frame_block(theme, theme.color_for(*status));
        frame.render_widget(Paragraph::new(line).block(block), area);
        return;
    }

    let spans = build_spans(app);
    frame.render_widget(
        Paragraph::new(Line::from(spans)).wrap(Wrap { trim: true }).block(frame_block(theme, theme.border)),
        area,
    );
}

/// Cuántas filas necesita la barra para no cortar atajos.
pub fn height_for(app: &App, width: u16) -> u16 {
    if app.toast.is_some() {
        return 1 + FRAME_ROWS;
    }
    let spans = build_spans(app);
    let total: usize = spans.iter().map(|s| s.content.chars().count()).sum();
    let usable = width.saturating_sub(FRAME_COLS).max(1) as usize;
    let lines = total.saturating_add(usable - 1) / usable;
    (lines.max(1) as u16).min(3) + FRAME_ROWS
}

fn build_spans(app: &App) -> Vec<Span<'static>> {
    let theme = &app.theme;
    let lang = app.lang;

    let mut spans = vec![
        key(theme, "TAB", theme.accent_secondary),
        label(theme, i18n::t(lang, Key::HbView)),
        key(theme, "1-6", theme.accent_secondary),
        label(theme, i18n::t(lang, Key::HbJump)),
    ];

    spans.extend(match app.active_tab {
        Tab::Now => vec![
            key(theme, "S", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbNextSession)),
            key(theme, "A", theme.ok),
            label(theme, i18n::t(lang, Key::HbAuto)),
            key(theme, "D", theme.info),
            label(theme, i18n::t(lang, Key::HbDemo)),
        ],
        Tab::Sessions => vec![
            key(theme, "↑↓", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbNavigate)),
            key(theme, "Enter", theme.ok),
            label(theme, i18n::t(lang, Key::HbPin)),
            key(theme, "A", theme.ok),
            label(theme, i18n::t(lang, Key::HbAuto)),
        ],
        Tab::Activity => vec![
            key(theme, "↑↓", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HelpScroll)),
            key(theme, "/", theme.coral),
            label(theme, i18n::t(lang, Key::HbSearch)),
            key(theme, "F", theme.violet),
            label(theme, i18n::t(lang, Key::HbFilter)),
            key(theme, "P", theme.violet),
            label(theme, i18n::t(lang, Key::HbProject)),
            key(theme, "␣", theme.accent_quaternary),
            label(theme, i18n::t(lang, Key::HbPause)),
            key(theme, "Esc", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbClear)),
        ],
        Tab::SystemCheck => vec![
            key(theme, "↑↓", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbNavigate)),
            key(theme, "R", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbRecheck)),
        ],
        Tab::Office => vec![
            key(theme, "S", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbNextSession)),
            key(theme, "A", theme.ok),
            label(theme, i18n::t(lang, Key::HbAuto)),
        ],
        Tab::Stats => vec![
            key(theme, "S", theme.accent_secondary),
            label(theme, i18n::t(lang, Key::HbNextSession)),
        ],
    });

    spans.push(key(theme, "M", theme.coral));
    spans.push(label(theme, i18n::t(lang, Key::HbMascot)));
    spans.push(key(theme, "V", theme.accent_quaternary));
    spans.push(label(theme, i18n::t(lang, Key::HbSound)));
    spans.push(key(theme, "N", theme.info));
    spans.push(label(theme, i18n::t(lang, Key::HbNotify)));
    spans.push(key(theme, "C", theme.accent_primary));
    spans.push(label(theme, i18n::t(lang, Key::HbConfig)));
    spans.push(key(theme, "H", theme.accent_secondary));
    spans.push(label(theme, i18n::t(lang, Key::SidebarHelp)));
    spans.push(key(theme, "Q", theme.error));
    spans.push(label(theme, i18n::t(lang, Key::HbQuit)));

    spans
}

/// Espacio de no corte: el wrap de ratatui no parte líneas ahí, así cada
/// atajo (capuchón + acción, aunque la acción tenga varias palabras) queda
/// entero en una línea y sólo se corta entre atajos.
const NBSP: char = '\u{a0}';

fn key(theme: &Theme, text: &str, color: Color) -> Span<'static> {
    Span::styled(format!(" {text}{NBSP}"), theme.plate_style(color))
}

fn label(theme: &Theme, text: &str) -> Span<'static> {
    let glued = text.replace(' ', &NBSP.to_string());
    Span::styled(format!("{NBSP}{glued}   "), theme.label_style())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::app;
    use ratatui::{Terminal, backend::TestBackend};

    /// Filas interiores (sin el marco) de la barra dibujada a `width` columnas.
    fn rows(app: &App, width: u16) -> Vec<String> {
        let height = height_for(app, width);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| render(frame, frame.area(), app)).unwrap();
        let buffer = terminal.backend().buffer();
        (1..height - 1)
            .map(|y| (2..width - 2).map(|x| buffer[(x, y)].symbol()).collect::<String>())
            .collect()
    }

    #[test]
    fn ningun_atajo_queda_partido_entre_lineas() {
        let caps = ["TAB", "1-6", "S", "A", "D", "↑↓", "Enter", "/", "F", "P", "␣", "Esc", "R", "M", "V", "N", "C", "H", "Q"];
        let mut app = app();
        for tab in Tab::ALL {
            app.active_tab = tab;
            for width in 40..=160 {
                for row in rows(&app, width) {
                    let row = row.replace('\u{a0}', " ");
                    let last = row.split_whitespace().last().unwrap_or("");
                    assert!(!caps.contains(&last), "{tab:?} a {width} columnas: {row:?}");
                }
            }
        }
    }

    #[test]
    fn el_marco_suma_dos_filas() {
        let mut app = app();
        assert_eq!(height_for(&app, 400), 1 + FRAME_ROWS);
        app.toast = Some(("guardado".into(), crate::theme::Status::Ok));
        assert_eq!(height_for(&app, 40), 1 + FRAME_ROWS);
    }
}
