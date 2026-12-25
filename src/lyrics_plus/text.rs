//! This fork's own interface texts, in English and Polish.
//!
//! They stay out of `assets/i18n`, whose catalogues must be complete in all
//! 18 languages and come from upstream: adding to them would conflict with
//! every upstream translation update. Other languages show English.

use crate::i18n::Locale;

macro_rules! texts {
    ($($name:ident: $english:literal, $polish:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Text { $($name),* }

        impl Text {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$name),*];

            fn english(self) -> &'static str {
                match self { $(Self::$name => $english),* }
            }

            fn polish(self) -> &'static str {
                match self { $(Self::$name => $polish),* }
            }
        }
    };
}

texts! {
    Options: "Lyrics options", "Opcje tekstu";
    Sources: "Sources", "Źródła";
    SourcesDetail: "When several have the same kind of lyrics, the upper one is shown.",
        "Gdy kilka źródeł ma taki sam rodzaj tekstu, pokazywane jest to wyżej.";
    LocalFile: "Local file", "Plik lokalny";
    LocalDetail: "A file you load for the song, or the words in a local track.",
        "Plik wczytany dla utworu albo tekst zapisany w lokalnym utworze.";
    SpotifyDetail: "Spotify's own lyrics, timed by line.",
        "Własne teksty Spotify, synchronizowane co wers.";
    LrclibDetail: "Free and open. Timed by line, and by word where someone did.",
        "Darmowe i otwarte. Synchronizacja co wers, a czasem co słowo.";
    LrcredDetail: "Timed by word, by line, or plain.",
        "Synchronizacja co słowo, co wers albo zwykły tekst.";
    NeteaseDetail: "Best for Asian music, with Chinese translations. Unofficial.",
        "Najlepsze dla muzyki azjatyckiej, z chińskimi tłumaczeniami. Nieoficjalne.";
    MoveUp: "Move up", "Przesuń wyżej";
    MoveDown: "Move down", "Przesuń niżej";
    Mode: "Mode", "Tryb";
    ModeDetail: "Auto prefers karaoke, then synced lyrics. Karaoke and Synced show only lyrics timed that way.",
        "Auto wybiera karaoke, a gdy go nie ma, tekst zsynchronizowany. Karaoke i Zsynchronizowany pokazują tylko teksty z taką synchronizacją.";
    NoKaraoke: "No karaoke for this song", "Brak karaoke dla tego utworu";
    NotSynced: "No synced lyrics for this song", "Brak zsynchronizowanego tekstu dla tego utworu";
    OtherTiming: "Switch to Auto mode to see its lyrics.", "Przełącz na tryb Auto, żeby zobaczyć tekst.";
    ModeAuto: "Auto", "Auto";
    ModeKaraoke: "Karaoke", "Karaoke";
    ModeSynced: "Synced", "Zsynchronizowany";
    ModeUnsynced: "Plain text", "Zwykły tekst";
    Translation: "Translation", "Tłumaczenie";
    TranslationDetail: "Under each line, when the source has one (Netease).",
        "Pod każdym wersem, jeśli źródło je ma (Netease).";
    Romanization: "Romanization", "Zapis łaciński";
    RomanizationDetail: "Korean, Japanese kana and Chinese in Latin letters.",
        "Koreański, japońska kana i chiński alfabetem łacińskim.";
    Alignment: "Alignment", "Wyrównanie";
    AlignmentDetail: "Where the lines sit across the view.",
        "Położenie wersów w poziomie.";
    Left: "Left", "Do lewej";
    Center: "Center", "Do środka";
    Right: "Right", "Do prawej";
    Size: "Text size", "Rozmiar tekstu";
    SizeDetail: "In the lyrics panel and in full screen.",
        "W panelu tekstu i na pełnym ekranie.";
    Delay: "Delay for all songs", "Opóźnienie dla wszystkich utworów";
    DelayDetail: "Positive shows the lyrics later, negative earlier.",
        "Wartość dodatnia pokazuje tekst później, ujemna wcześniej.";
    TrackDelay: "Delay for this song", "Opóźnienie dla tego utworu";
    Later: "Later", "Później";
    Earlier: "Earlier", "Wcześniej";
    Reset: "Reset", "Wyzeruj";
    LoadFile: "Load lyrics from a file…", "Wczytaj tekst z pliku…";
    ForgetFile: "Remove the loaded file", "Usuń wczytany plik";
    FileFailed: "Couldn't load the lyrics: {error}", "Nie udało się wczytać tekstu: {error}";
    From: "Lyrics from {source}", "Tekst z: {source}";
    ChooseSource: "Lyrics source", "Źródło tekstu";
    Automatic: "Automatic", "Automatycznie";
    HasKaraoke: "karaoke", "karaoke";
    HasLines: "synced", "zsynchronizowany";
    HasPlain: "plain text", "zwykły tekst";
    HasNoWords: "instrumental", "instrumentalny";
    HasNothing: "no lyrics", "brak tekstu";
    NotReached: "not reachable", "niedostępne";
}

/// `text` in the interface's language, or in English.
pub fn text(locale: Locale, text: Text) -> &'static str {
    match locale {
        Locale::Polish => text.polish(),
        _ => text.english(),
    }
}

/// A source's name in the interface's language.
pub fn source(locale: Locale, source: super::Source) -> &'static str {
    match source {
        super::Source::Local => text(locale, Text::LocalFile),
        other => other.name(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_every_text_with_its_placeholders() {
        for text in Text::ALL {
            let (english, polish) = (text.english(), text.polish());
            assert!(!english.is_empty() && !polish.is_empty(), "{text:?}");
            for placeholder in ["{error}", "{source}"] {
                assert_eq!(
                    english.contains(placeholder),
                    polish.contains(placeholder),
                    "{text:?}"
                );
            }
        }
    }
}
