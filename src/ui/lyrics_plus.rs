//! The controls of Lyrics Plus: the options menu in the lyrics header, and
//! the small lines under the words.

use egui::{Align, Color32, FontId, Layout, Rect, Ui};

use crate::app::App;
use crate::lyrics_plus::text::{self, Text};
use crate::lyrics_plus::{DELAY_STEP_MS, Extras, Kind, LyricsPlusSettings, Mode, Source};
use crate::model::Action;
use crate::theme::{self, Icon, Palette};

pub(super) fn mode_name(locale: crate::i18n::Locale, mode: Mode) -> &'static str {
    let name = match mode {
        Mode::Auto => Text::ModeAuto,
        Mode::Karaoke => Text::ModeKaraoke,
        Mode::Synced => Text::ModeSynced,
        Mode::Unsynced => Text::ModeUnsynced,
    };
    text::text(locale, name)
}

/// `+0.3 s`, `-1.0 s` or `0 s`.
pub(super) fn delay_label(delay_ms: i32) -> String {
    if delay_ms == 0 {
        "0 s".to_owned()
    } else {
        format!("{:+.1} s", f64::from(delay_ms) / 1000.0)
    }
}

/// The button that opens the options, for the panel and for full screen.
pub(super) fn options_button(app: &mut App, ui: &mut Ui, palette: &Palette) {
    let locale = app.locale;
    let label = text::text(locale, Text::Options);
    let button = theme::icon_button(
        ui,
        Icon::Ellipsis,
        18.0,
        palette.secondary,
        palette.text,
        label,
    );
    fastframe_ui::Menu::new().show(&button, |ui| options(app, ui));
}

/// The options themselves. Changes that need other lyrics ask for them; the
/// rest redraws what is there.
pub(super) fn options(app: &mut App, ui: &mut fastframe_ui::MenuUi<'_>) {
    let locale = app.locale;
    let say = |name| text::text(locale, name);
    let playing = app.now_playing().filter(|now| !now.is_episode);
    if let Some(now) = &playing {
        sources(app, ui, &now.uri);
        ui.separator();
    }
    let current = app.settings.lyrics_plus.mode;
    let mode_label = format!("{}: {}", say(Text::Mode), mode_name(locale, current));
    let mut picked = None;
    ui.submenu(fastframe_ui::MenuItem::new(mode_label), |ui| {
        for mode in Mode::ALL {
            let item = fastframe_ui::MenuItem::new(mode_name(locale, mode));
            if ui.add(item.checked(mode == current)).clicked() {
                picked = Some(mode);
            }
        }
    });
    if let Some(mode) = picked.filter(|mode| *mode != current) {
        app.settings.lyrics_plus.mode = mode;
        app.actions.push(Action::SettingsChanged);
        app.actions.push(Action::RefreshLyrics);
    }
    let translated = app.lyrics_extras.has_translation();
    let romanized = app.lyrics_extras.has_romanization();
    for (name, on, available) in [
        (
            Text::Translation,
            &mut app.settings.lyrics_plus.translation,
            translated,
        ),
        (
            Text::Romanization,
            &mut app.settings.lyrics_plus.romanization,
            romanized,
        ),
    ] {
        let item = fastframe_ui::MenuItem::new(say(name))
            .checked(*on)
            .disabled(!available);
        if ui.add(item).clicked() && available {
            *on = !*on;
            app.actions.push(Action::SettingsChanged);
        }
    }
    let Some(now) = playing else {
        return;
    };
    ui.separator();
    // Each source times the song its own way, so there is a delay to set
    // only for the lyrics on show.
    if let Some(source) = app.lyrics_extras.source {
        let delay = app.settings.lyrics_plus.track_delay(&now.uri, Some(source));
        let delay_text = format!("{}: {}", say(Text::TrackDelay), delay_label(delay));
        ui.submenu(fastframe_ui::MenuItem::new(delay_text), |ui| {
            for (name, to) in [
                (Text::Later, delay + DELAY_STEP_MS),
                (Text::Earlier, delay - DELAY_STEP_MS),
                (Text::Reset, 0),
            ] {
                // The menu stays open: finding the right delay takes a few.
                let item = fastframe_ui::MenuItem::new(say(name)).keep_open();
                if ui.add(item).clicked() {
                    app.settings
                        .lyrics_plus
                        .set_track_delay(&now.uri, source, to);
                    app.actions.push(Action::SettingsChanged);
                }
            }
        });
        ui.separator();
    }
    if ui.item(say(Text::LoadFile)).clicked() {
        app.actions.push(Action::LoadLyricsFile);
    }
    if app.lyrics_answers.own_file && ui.item(say(Text::ForgetFile)).clicked() {
        app.actions.push(Action::ForgetLyricsFile);
    }
}

/// Where the lyrics come from. It opens the list of all the sources and what
/// each of them has for the song at `uri`; a click on one shows its lyrics
/// whenever this song plays, and `Automatic` leaves it to the mode again.
fn sources(app: &mut App, ui: &mut fastframe_ui::MenuUi<'_>, uri: &str) {
    let locale = app.locale;
    let say = |name| text::text(locale, name);
    let label = match app.lyrics_extras.source {
        Some(source) => say(Text::From).replace("{source}", text::source(locale, source)),
        None => say(Text::ChooseSource).to_owned(),
    };
    let wish = app.settings.lyrics_plus.wish(uri);
    let mut picked = None;
    let list = ui.submenu(fastframe_ui::MenuItem::new(label), |ui| {
        let automatic = fastframe_ui::MenuItem::new(say(Text::Automatic));
        if ui.add(automatic.checked(wish.pick.is_none())).clicked() {
            picked = Some(None);
        }
        ui.separator();
        for source in wish.order.iter().copied() {
            let kind = app.lyrics_answers.kind(source);
            // Few songs come with a file, and the others need not say so.
            if source == Source::Local && !matches!(kind, Some(Some(_))) {
                continue;
            }
            let (has, usable) = match kind {
                Some(Some(kind)) => (say(kind_name(kind)), wish.mode.shows(kind)),
                Some(None) => (say(Text::HasNothing), false),
                None if app.lyrics_unreachable.contains(&source) => (say(Text::NotReached), true),
                None => ("\u{2026}", true),
            };
            let name = text::source(locale, source);
            let item = fastframe_ui::MenuItem::new(name)
                .shortcut_text(has)
                .accessibility_label(format!("{name}, {has}"))
                .checked(wish.pick == Some(source))
                .disabled(!usable);
            if ui.add(item).clicked() && usable {
                picked = Some(Some(source));
            }
        }
    });
    // The list is open: find out what the rest of them have.
    if list.inner.is_some() && app.lyrics_sources_unheard() {
        app.actions.push(Action::AskEveryLyricsSource);
    }
    if let Some(pick) = picked.filter(|pick| *pick != wish.pick) {
        app.settings.lyrics_plus.set_track_source(uri, pick);
        app.actions.push(Action::SettingsChanged);
        app.actions.push(Action::RefreshLyrics);
    }
}

fn kind_name(kind: Kind) -> Text {
    match kind {
        Kind::Words => Text::HasKaraoke,
        Kind::Lines => Text::HasLines,
        Kind::Plain => Text::HasPlain,
        Kind::Instrumental => Text::HasNoWords,
    }
}

/// One wrapped line, its rows on the side `align` names. Text that reads
/// right to left keeps its own rows' edge and moves as a block.
pub(super) fn line_galley(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    wrap_width: f32,
    align: Align,
) -> std::sync::Arc<egui::Galley> {
    if align == Align::Min || fastframe_ui::bidi::has_rtl(text) {
        return crate::bidi::layout(painter, text, font, color, wrap_width, usize::MAX, None);
    }
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, wrap_width);
    job.wrap.break_anywhere = false;
    job.halign = align;
    painter.layout_job(job)
}

/// Draws `add` with its widgets on the side `align` names.
pub(super) fn aligned<R>(ui: &mut Ui, align: Align, add: impl FnOnce(&mut Ui) -> R) -> R {
    if align == Align::Min {
        add(ui)
    } else {
        ui.with_layout(Layout::top_down(align), add).inner
    }
}

/// The size of the lines under the words, against the words' own.
const UNDER_SIZE: f32 = 0.62;

/// Draws the reading and the translation of the line at `index` under
/// `line`, and gives the room all of it takes.
#[allow(clippy::too_many_arguments)]
pub(super) fn under_line(
    ui: &mut Ui,
    extras: &Extras,
    settings: &LyricsPlusSettings,
    index: usize,
    line: Rect,
    line_size: f32,
    color: Color32,
    wrap_width: f32,
) -> Rect {
    let align = settings.alignment.align();
    let mut all = line;
    for text in extras.under(index, settings) {
        let font = theme::regular((line_size * UNDER_SIZE).max(10.0));
        let galley = line_galley(ui.painter(), text, font, color, wrap_width, align);
        let rect = aligned(ui, align, |ui| ui.add(egui::Label::new(galley)).rect);
        all = all.union(rect);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delay_reads_with_its_sign() {
        assert_eq!(delay_label(0), "0 s");
        assert_eq!(delay_label(300), "+0.3 s");
        assert_eq!(delay_label(-1_000), "-1.0 s");
    }
}
