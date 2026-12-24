//! Korean, Japanese kana and Chinese in Latin letters.
//!
//! Korean follows the Revised Romanization letter by letter, kana follow
//! Hepburn, and Chinese is read by the `pinyin` crate's table. Kanji have no
//! reading without a dictionary and stay as they are.

use pinyin::ToPinyin;

use crate::lyrics::Lyrics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Korean,
    Japanese,
    Chinese,
}

fn is_hangul(c: char) -> bool {
    ('가'..='힣').contains(&c)
}

fn is_kana(c: char) -> bool {
    matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヺ' | 'ー')
}

fn is_han(c: char) -> bool {
    matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}')
}

/// The script a song is in. Kana decide first: Japanese lines without any
/// are still Japanese, not Chinese.
fn script(lyrics: &Lyrics) -> Option<Script> {
    let has = |test: fn(char) -> bool| lyrics.lines.iter().any(|line| line.text.chars().any(test));
    if has(is_kana) {
        Some(Script::Japanese)
    } else if has(is_hangul) {
        Some(Script::Korean)
    } else if has(is_han) {
        Some(Script::Chinese)
    } else {
        None
    }
}

/// Each line in Latin letters, empty for one that already is. Empty as a
/// whole for a song that needs none.
pub fn lines(lyrics: &Lyrics) -> Vec<String> {
    let Some(script) = script(lyrics) else {
        return Vec::new();
    };
    lyrics
        .lines
        .iter()
        .map(|line| {
            let read = match script {
                Script::Korean => korean(&line.text),
                Script::Japanese => kana(&line.text),
                Script::Chinese => chinese(&line.text),
            };
            if read == line.text {
                String::new()
            } else {
                read
            }
        })
        .collect()
}

const INITIALS: [&str; 19] = [
    "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p",
    "h",
];
const VOWELS: [&str; 21] = [
    "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we",
    "wi", "yu", "eu", "ui", "i",
];
const FINALS: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p",
    "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];
/// What a final consonant sounds like carried into a syllable that starts
/// with a vowel. Clusters leave their first half behind.
const CARRIED: [&str; 28] = [
    "", "g", "kk", "ks", "n", "nj", "n", "d", "r", "lg", "lm", "lb", "ls", "lt", "lp", "r", "m",
    "b", "ps", "s", "ss", "ng", "j", "ch", "k", "t", "p", "",
];
const SILENT_INITIAL: u32 = 11;

fn korean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !is_hangul(c) {
            out.push(c);
            continue;
        }
        let syllable = c as u32 - '가' as u32;
        out.push_str(INITIALS[(syllable / 588) as usize]);
        out.push_str(VOWELS[(syllable % 588 / 28) as usize]);
        let last = (syllable % 28) as usize;
        let before_vowel = chars
            .peek()
            .filter(|next| is_hangul(**next))
            .is_some_and(|next| (*next as u32 - '가' as u32) / 588 == SILENT_INITIAL);
        out.push_str(if before_vowel {
            CARRIED[last]
        } else {
            FINALS[last]
        });
    }
    out
}

/// Kana in Hepburn, everything else as it was.
fn kana(text: &str) -> String {
    // Katakana sit a fixed distance above hiragana, so one table reads both.
    let chars: Vec<char> = text
        .chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut doubled = false;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        at += 1;
        if c == 'っ' {
            doubled = true;
            continue;
        }
        if c == 'ー' {
            if let Some(vowel) = out.chars().last().filter(|c| "aiueo".contains(*c)) {
                out.push(vowel);
            }
            continue;
        }
        let Some(read) = syllable(c) else {
            doubled = false;
            out.push(match c {
                '、' => ',',
                '。' => '.',
                '\u{3000}' => ' ',
                _ => c,
            });
            continue;
        };
        let mut read = read.to_owned();
        if let Some(small) = chars.get(at).copied()
            && let Some(joined) = contracted(&read, small)
        {
            read = joined;
            at += 1;
        }
        if std::mem::take(&mut doubled) {
            match read.chars().next() {
                Some('c') => out.push('t'),
                Some(first) if !"aiueon".contains(first) => out.push(first),
                _ => {}
            }
        }
        out.push_str(&read);
    }
    out
}

/// `read` with the small kana after it: `ki` and `ゃ` are `kya`.
fn contracted(read: &str, small: char) -> Option<String> {
    let vowel = match small {
        'ゃ' => "a",
        'ゅ' => "u",
        'ょ' => "o",
        'ぁ' => "a",
        'ぃ' => "i",
        'ぇ' => "e",
        'ぉ' => "o",
        _ => return None,
    };
    let stem = &read[..read.len().checked_sub(1)?];
    if matches!(small, 'ゃ' | 'ゅ' | 'ょ') {
        return read.ends_with('i').then(|| match stem {
            "" => format!("iy{vowel}"),
            "sh" | "ch" | "j" => format!("{stem}{vowel}"),
            _ => format!("{stem}y{vowel}"),
        });
    }
    // The small vowels spell sounds from other languages: `フ` and `ァ`.
    match read {
        "fu" | "vu" | "shi" | "chi" | "ji" | "te" | "de" | "tsu" => Some(format!("{stem}{vowel}")),
        "u" => Some(format!("w{vowel}")),
        _ => None,
    }
}

fn syllable(c: char) -> Option<&'static str> {
    Some(match c {
        'あ' | 'ぁ' => "a",
        'い' | 'ぃ' => "i",
        'う' | 'ぅ' => "u",
        'え' | 'ぇ' => "e",
        'お' | 'ぉ' | 'を' => "o",
        'か' | 'ゕ' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' | 'ゖ' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' | 'ぢ' => "ji",
        'ず' | 'づ' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' | 'ゃ' => "ya",
        'ゆ' | 'ゅ' => "yu",
        'よ' | 'ょ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' | 'ゎ' => "wa",
        'ん' => "n",
        'ゔ' => "vu",
        _ => return None,
    })
}

/// Pinyin with tone marks, a space between syllables.
fn chinese(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut after_syllable = false;
    for c in text.chars() {
        match c.to_pinyin() {
            Some(read) => {
                if !out.is_empty() && !out.ends_with(char::is_whitespace) {
                    out.push(' ');
                }
                out.push_str(read.with_tone());
                after_syllable = true;
            }
            None => {
                if after_syllable && c.is_alphanumeric() {
                    out.push(' ');
                }
                out.push(c);
                after_syllable = false;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<String> {
        lines(&crate::lyrics::from_text(text).unwrap())
    }

    #[test]
    fn korean_syllables_and_carried_consonants() {
        assert_eq!(korean("한국어"), "hangugeo");
        assert_eq!(korean("서울 2026"), "seoul 2026");
        assert_eq!(korean("감사합니다"), "gamsahapnida");
    }

    #[test]
    fn kana_in_hepburn() {
        assert_eq!(kana("さくら"), "sakura");
        assert_eq!(kana("きょう、がっこう"), "kyou,gakkou");
        assert_eq!(kana("マッチ コーヒー"), "matchi koohii");
        assert_eq!(kana("ファン ウィ ジャズ"), "fan wi jazu");
        assert_eq!(kana("っ"), "");
    }

    #[test]
    fn chinese_with_tones() {
        assert_eq!(chinese("中国 OK"), "zhōng guó OK");
        assert_eq!(chinese("第1首"), "dì 1 shǒu");
    }

    #[test]
    fn the_song_decides_the_script_and_latin_lines_stay_out() {
        assert!(read("A test line").is_empty());
        assert_eq!(read("한국\nA test line"), ["hanguk", ""]);
        // Kanji alone in a Japanese song are not read as Chinese.
        assert_eq!(read("東京\nさくら"), ["", "sakura"]);
        assert_eq!(read("东京"), ["dōng jīng"]);
    }
}
