use std::io::BufRead;

use crate::types::GoodsReceipt;

use std::sync::OnceLock;
use regex::Regex;
use crate::error::{LineError, ParseError};

pub(crate) struct PropertyRegexes {
    pub(crate) date: Regex,
    pub(crate) name: Regex,
    pub(crate) qty: Regex,
}

pub(crate) fn regexes() -> &'static PropertyRegexes {
    static RE: OnceLock<PropertyRegexes> = OnceLock::new();
    RE.get_or_init(|| PropertyRegexes {
        date: Regex::new(r"(?:^|\s)(\d{4}\.\d{2}\.\d{2})(?:\s|$)").unwrap(),
        name: Regex::new(r#""([^"]*)""#).unwrap(),
        qty: Regex::new(r"(?:^|\s)(\d+)(?:\s|$)").unwrap(),
    })
}

/// Вспомогательная функция: ищет ровно одно совпадение по регулярке и вырезает его из строки
pub(crate) fn extract_single(re: &Regex, text: &mut String, field: &'static str) -> Result<String, ParseError> {
    let matches: Vec<_> = re.captures_iter(text).collect();
    match matches.len() {
        0 => Err(ParseError::MissingField(field)),
        1 => {
            let full = matches[0].get(0).unwrap();
            let val = matches[0][1].to_string();
            text.replace_range(full.range(), " "); // заменяем на пробел, чтобы не склеить соседние токены
            Ok(val)
        }
        _ => Err(ParseError::DuplicateField(field)),
    }
}

pub(crate) fn process_input<R: BufRead>(reader: R, stop_on_empty: bool,) -> Vec<Result<GoodsReceipt, LineError>> {
    reader
        .lines()
        .enumerate()
        .map_while(|(idx, res)| res.ok().map(|line| (idx + 1, line)))
        .take_while(|(_, line)| !stop_on_empty || !line.trim().is_empty())
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(line_num, line)| {
            line.parse::<GoodsReceipt>()
                .map_err(|error| LineError { line: line_num, error })
        })
        .collect()
}
