use std::io::{Write, stdin, stdout};

use chrono::NaiveDate;

use crate::types::GoodsReceipt;

pub(crate) fn sort_by_quantity(data: &mut Vec<GoodsReceipt>) {
    let mut order: String = Default::default();
    print!("Сортировка по количеству (1 — по возрастанию, 2 — по убыванию): ");
    stdout().flush().unwrap();
    stdin().read_line(&mut order).unwrap();

    match order.trim() {
        "1" => data.sort_by_key(|item| item.quantity),
        "2" => data.sort_by_key(|item| std::cmp::Reverse(item.quantity)),
        _ => {
            return;
        }
    }
}

fn filter_by_date(
    data: &[GoodsReceipt],
    target_date: NaiveDate,
) -> impl Iterator<Item = &GoodsReceipt> {
    data.iter().filter(move |r| r.date == target_date)
}

pub(crate) fn run_date_filter(data: &mut Vec<GoodsReceipt>) {
    let mut raw_date: String = Default::default();
    print!("Введите дату: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut raw_date).unwrap();
    let Ok(target) = NaiveDate::parse_from_str(raw_date.trim(), "%Y.%m.%d") else {
        println!("Несуществующая дата");
        return;
    };
    let mut found = filter_by_date(data, target).peekable();
    print_filtered(&mut found);
}

fn print_filtered<'a, I>(items: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = &'a GoodsReceipt>,
{
    if items.peek().is_none() {
        println!("Записи за указанную дату не найдены.");
    } else {
        println!("Найденные записи:");
        items.for_each(|r| println!("{r}"));
    }
}
