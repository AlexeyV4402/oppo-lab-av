use std::io::BufRead;

use crate::types::{Date, GoodsReceipt};

pub(crate) fn process_input<R: BufRead>(reader: R) -> Vec<GoodsReceipt> {
    let mut res = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        if line.trim().is_empty() {
            break;
        }

        res.push(parse_receipt(&line));
    }
    res
}

pub(crate) fn tokenize(mut input: &str) -> Vec<(String, bool)> {
    let mut tokens = Vec::new();
    while !input.trim_start().is_empty() {
        input = input.trim_start();
        if let Some(rest) = input.strip_prefix('"') {
            let end = rest.find('"').expect("Незакрытая кавычка");
            tokens.push((rest[..end].to_string(), true));
            input = &rest[end + 1..];
        } else {
            let end = input.find(char::is_whitespace).unwrap_or(input.len());
            tokens.push((input[..end].to_string(), false));
            input = &input[end..];
        }
    }
    tokens
}

pub(crate) fn parse_date(s: &str) -> Option<Date> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some(Date {
        year: parts[0].parse().ok()?,
        month: parts[1].parse().ok()?,
        day: parts[2].parse().ok()?,
    })
}

pub(crate) fn parse_receipt(line: &str) -> GoodsReceipt {
    let tokens = tokenize(line);
    let _obj_type = &tokens[0].0;

    let mut date = None;
    let mut product_name = None;
    let mut quantity = None;

    for (val, is_quoted) in &tokens[1..] {
        if *is_quoted {
            product_name = Some(val.clone());
        } else if let Some(d) = parse_date(val) {
            date = Some(d);
        } else if let Ok(q) = val.parse::<u32>() {
            quantity = Some(q);
        }
    }

    GoodsReceipt {
        date: date.expect("Дата не найдена"),
        product_name: product_name.expect("Название товара не найдено"),
        quantity: quantity.expect("Количество не найдено"),
    }
}