use aviutl2::{AnyResult, config::get_language_text, generic::Effect};
use nucleo_matcher::{
    Matcher, Utf32String,
    pattern::{CaseMatching, Normalization, Pattern},
};
use unicode_segmentation::UnicodeSegmentation;

use super::EDIT;

pub struct Entry {
    pub effect: Effect,
    pub name: String,
    pub label: String,
    name_key: Utf32String,
    label_key: Utf32String,
}

// Keep one search character per displayed grapheme, including half-width kana with dakuten.
fn normalize(text: &str) -> String {
    const KANA: &str = "をぁぃぅぇぉゃゅょっーあいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわん";
    text.graphemes(true)
        .map(|g| {
            let mut chars = g.chars();
            let base = match chars.next().unwrap() {
                ch @ 'ｦ'..='ﾝ' => KANA.chars().nth(ch as usize - 'ｦ' as usize).unwrap(),
                ch @ 'ァ'..='ヶ' => char::from_u32(ch as u32 - 0x60).unwrap(),
                ch => ch,
            };
            match (base, chars.next()) {
                ('う', Some('ﾞ' | '\u{3099}')) => 'ゔ',
                (_, Some('ﾞ' | '\u{3099}'))
                    if "かきくけこさしすせそたちつてとはひふへほ".contains(base) =>
                {
                    char::from_u32(base as u32 + 1).unwrap()
                }
                (_, Some('ﾟ' | '\u{309a}')) if "はひふへほ".contains(base) => {
                    char::from_u32(base as u32 + 2).unwrap()
                }
                _ => base,
            }
        })
        .collect()
}

pub fn load() -> AnyResult<Vec<Entry>> {
    let path = aviutl2::config::app_data_path().join("aviutl2.ini");
    let config: aviutl2::alias::Table = std::fs::read_to_string(path)?.parse()?;
    let labels = config.get_table("Effect");
    Ok(EDIT
        .get_effects()
        .into_iter()
        .map(|effect| {
            let mut name = get_language_text(&effect.name, &effect.name);
            if name == effect.name {
                name = get_language_text("Effect", &effect.name);
            }
            let label = match labels
                .and_then(|t| t.get_table(&effect.name))
                .and_then(|t| t.get_value("label"))
            {
                Some(label) => get_language_text("Effect", label),
                None => "？？？".to_owned(),
            };
            Entry {
                name_key: normalize(&name).into(),
                label_key: normalize(&label).into(),
                effect,
                name,
                label,
            }
        })
        .collect())
}

#[derive(Default)]
pub struct Hit {
    pub index: usize,
    pub name: Vec<u32>,
    pub label: Vec<u32>,
    rank: (bool, u32),
}

pub fn search(entries: &[Entry], query: &str, matcher: &mut Matcher) -> Vec<Hit> {
    if query.is_empty() {
        return (0..entries.len())
            .map(|index| Hit {
                index,
                ..Hit::default()
            })
            .collect();
    }
    let pattern = Pattern::parse(&normalize(query), CaseMatching::Smart, Normalization::Smart);
    let mut hits: Vec<_> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let mut hit = Hit {
                index,
                ..Hit::default()
            };
            let name = pattern.indices(entry.name_key.slice(..), matcher, &mut hit.name);
            let label = pattern.indices(entry.label_key.slice(..), matcher, &mut hit.label);
            hit.rank = (name.is_some(), name.or(label)?);
            for (indices, score) in [(&mut hit.name, name), (&mut hit.label, label)] {
                if score.is_none() {
                    indices.clear();
                }
                indices.sort_unstable();
                indices.dedup();
            }
            Some(hit)
        })
        .collect();
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.rank));
    hits.truncate(100);
    hits
}
