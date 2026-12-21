use std::io::BufRead;
use std::sync::OnceLock;

use chrono::NaiveDate;
use fancy_regex::Regex;

use crate::types::GoodsReceipt;

fn receipt_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
    r#"^\s*(?:Receipt|Поступление)(?=.*\b(?P<date>\d{4}\.\d{2}\.\d{2})\b)(?=.*"(?P<name>[^"]*)")(?=.*\b(?P<qty>\d+)\b).*$"#
).unwrap()
    })
}

pub(crate) fn parse_receipt(line: &str) -> GoodsReceipt {
    let caps = receipt_regex()
        .captures(line)
        .unwrap()
        .expect("Строка не соответствует формату");

    let date = NaiveDate::parse_from_str(&caps["date"], "%Y.%m.%d")
        .expect("Некорректная календарная дата");
    let product_name = caps["name"].to_string();
    let quantity = caps["qty"].parse::<u32>().expect("Некорректное количество");

    GoodsReceipt {
        date,
        product_name,
        quantity,
    }
}

pub(crate) fn process_input<R: BufRead>(reader: R) -> Vec<GoodsReceipt> {
    reader
        .lines()
        .map_while(Result::ok)
        .take_while(|line| !line.trim().is_empty())
        .map(|line| parse_receipt(&line))
        .collect()
}
