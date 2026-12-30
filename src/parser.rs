//! Модуль лексико-синтаксического анализа на основе регулярных выражений и потокового чтения.
use std::io::BufRead;
use std::sync::OnceLock;

use regex::Regex;

use crate::error::{LineError, ParseError};
use crate::types::GoodsReceipt;

/// Набор скомпилированных регулярных выражений для извлечения свойств объекта [`GoodsReceipt`].
pub(crate) struct PropertyRegexes {
    /// Регулярное выражение для поиска даты в формате `гггг.мм.дд`.
    pub(crate) date: Regex,
    /// Регулярное выражение для поиска наименования товара в двойных кавычках.
    pub(crate) name: Regex,
    /// Регулярное выражение для поиска целочисленного количества товара.
    pub(crate) qty: Regex,
}

/// Возвращает статически кэшированный экземпляр [`PropertyRegexes`].
///
/// Регулярные выражения компилируются однократно при первом обращении с помощью [`On
pub(crate) fn regexes() -> &'static PropertyRegexes {
    static RE: OnceLock<PropertyRegexes> = OnceLock::new();
    RE.get_or_init(|| PropertyRegexes {
        date: Regex::new(r"(?:^|\s)(\d{4}\.\d{2}\.\d{2})").unwrap(),
        name: Regex::new(r#""([^"]*)""#).unwrap(),
        qty: Regex::new(r"(?:^|\s)(\d+)").unwrap(),
    })
}

/// Ищет ровно одно совпадение по регулярному выражению `re` в строке `text` и вырезает его.
///
/// Найденный фрагмент заменяется на пробел во избежание склеивания соседних токенов.
///
/// # Ошибки
/// Возвращает [`ParseError::MissingField`], если свойство не найдено,
/// или [`ParseError::DuplicateField`], если найдено более одного совпадения.
pub(crate) fn extract_single(
    re: &Regex,
    text: &mut String,
    field: &'static str,
) -> Result<String, ParseError> {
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

/// Построчно считывает и разбирает записи о поступлениях из любого буферизованного потока [`BufRead`].
///
/// При `stop_on_empty = true` чтение прекращается при встрече первой пустой строки (режим консоли);
/// при `stop_on_empty = false` пустые строки пропускаются с сохранением сквозной нумерации (режим файла).
pub(crate) fn process_input<R: BufRead>(
    reader: R,
    stop_on_empty: bool,
) -> Vec<Result<GoodsReceipt, LineError>> {
    reader
        .lines()
        .enumerate()
        .map_while(|(idx, res)| res.ok().map(|line| (idx + 1, line)))
        .take_while(|(_, line)| !stop_on_empty || !line.trim().is_empty())
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(line_num, line)| {
            line.parse::<GoodsReceipt>().map_err(|error| LineError {
                line: line_num,
                error,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use chrono::NaiveDate;

    use super::*;
    use crate::menu::{MenuEntry, MenuStorage};

    #[test]
    fn parses_valid_receipts_in_any_order() {
        let r1: GoodsReceipt = r#"Receipt 2026.12.08 "Клавиатура механическая" 15"#
            .parse()
            .unwrap();
        let r2: GoodsReceipt = r#"Поступление "Клавиатура механическая" 15 2026.12.08"#
            .parse()
            .unwrap();
        let r3: GoodsReceipt = r#"   Receipt   42   2026.01.05   "Мышь 2026.02.30"   "#
            .parse()
            .unwrap();

        assert_eq!(r1.date, NaiveDate::from_ymd_opt(2026, 12, 8).unwrap());
        assert_eq!(r1.product_name, "Клавиатура механическая");
        assert_eq!(r1.quantity, 15);

        assert_eq!(r1.date, r2.date);
        assert_eq!(r1.product_name, r2.product_name);
        assert_eq!(r1.quantity, r2.quantity);

        assert_eq!(r3.product_name, "Мышь 2026.02.30");
        assert_eq!(r3.quantity, 42);
    }

    #[test]
    fn validates_calendar_and_leap_years() {
        assert!(r#"Receipt 2024.02.29 "Високосный год" 1"#.parse::<GoodsReceipt>().is_ok());

        assert_eq!(
            r#"Receipt 2026.02.29 "Невисокосный год" 1"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::InvalidCalendarDate("2026.02.29".into())
        );

        assert_eq!(
            r#"Receipt 2026.13.01 "Тринадцатый месяц" 1"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::InvalidCalendarDate("2026.13.01".into())
        );
    }

    #[test]
    fn detects_object_type_and_syntax_errors() {
        assert_eq!(
            "   ".parse::<GoodsReceipt>().unwrap_err(),
            ParseError::EmptyLine
        );
        assert_eq!(
            "Receipt".parse::<GoodsReceipt>().unwrap_err(),
            ParseError::InvalidObjectType("Receipt".into())
        );
        assert_eq!(
            r#"Order 2026.05.10 "Монитор" 5"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::InvalidObjectType("Order".into())
        );
        assert_eq!(
            r#"Receipt 2026.05.10 "Незакрытая кавычка 5"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::UnclosedQuote
        );
        assert_eq!(
            r#"Receipt 2026.05.10 "Монитор" 5 лишнее_слово"#
                .parse::<GoodsReceipt>()
                .unwrap_err(),
            ParseError::UnexpectedToken("лишнее_слово".into())
        );
    }

    #[test]
    fn detects_missing_and_duplicate_fields() {
        assert_eq!(
            r#"Receipt 2026.05.10 "Монитор""#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::MissingField("количество")
        );
        assert_eq!(
            r#"Receipt "Монитор" 5"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::MissingField("дата")
        );
        assert_eq!(
            r#"Receipt 2026.05.10 5"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::MissingField("наименование товара")
        );
        assert_eq!(
            r#"Receipt 2026.05.10 "Монитор" 5 10"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::DuplicateField("количество")
        );
    }

    #[test]
    fn validates_business_invariants() {
        assert_eq!(
            r#"Receipt 2026.05.10 "" 5"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::EmptyProductName
        );
        assert_eq!(
            r#"Receipt 2026.05.10 "Монитор" 0"#.parse::<GoodsReceipt>().unwrap_err(),
            ParseError::ZeroQuantity
        );
    }

    #[test]
    fn process_input_tracks_line_numbers_and_stop_flag() {
        let input = "Receipt 2026.01.10 \"Мышь\" 3\n\
                     \n\
                     Receipt 2026.02.30 \"Битая дата\" 1\n\
                     Receipt \"Кабель\" 10 2026.03.15\n";

        // Режим файла (stop_on_empty = false): читает до конца, сохраняет точные номера строк
        let file_res = process_input(Cursor::new(input), false);
        assert_eq!(file_res.len(), 3);
        assert!(file_res[0].is_ok());
        assert_eq!(
            file_res[1],
            Err(LineError {
                line: 3,
                error: ParseError::InvalidCalendarDate("2026.02.30".into()),
            })
        );
        assert!(file_res[2].is_ok());

        // Режим консоли (stop_on_empty = true): останавливается на 2-й пустой строке
        let console_res = process_input(Cursor::new(input), true);
        assert_eq!(console_res.len(), 1);
    }

    #[test]
    fn menu_assigns_sequential_keys() {
        fn dummy(_: &mut Vec<GoodsReceipt>) {}

        let menu = MenuStorage::new([
            MenuEntry::new("Первый", dummy),
            MenuEntry::new("Второй", dummy),
        ]);

        assert_eq!(menu.len(), 2);
        assert_eq!(menu.get_entry("1").unwrap().title, "Первый");
        assert_eq!(menu.get_entry("2").unwrap().title, "Второй");
        assert!(menu.get_entry("3").is_none());
    }
}
