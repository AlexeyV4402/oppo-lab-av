//! Модуль сортировки и фильтрации списка поступлений товаров.

use std::io::{Write, stdin, stdout};

use chrono::NaiveDate;

use crate::types::GoodsReceipt;

/// Сортирует вектор поступлений `data` на месте по количеству товара (`quantity`)
/// по возрастанию или убыванию в зависимости от выбора пользователя.
#[allow(clippy::ptr_arg)]
pub(crate) fn sort_by_quantity(data: &mut Vec<GoodsReceipt>) {
    let mut order: String = Default::default();
    print!("Сортировка по количеству (1 — по возрастанию, 2 — по убыванию): ");
    let _ = stdout().flush();
    let _ = stdin().read_line(&mut order);

    match order.trim() {
        "1" => data.sort_by_key(|item| item.quantity),
        "2" => data.sort_by_key(|item| std::cmp::Reverse(item.quantity)),
        _ => {
        }
    }
}

/// Возвращает ленивый итератор по записям из `data`, дата которых совпадает с `target_date`.
fn filter_by_date(
    data: &[GoodsReceipt],
    target_date: NaiveDate,
) -> impl Iterator<Item = &GoodsReceipt> {
    data.iter().filter(move |r| r.date == target_date)
}

/// Запрашивает целевую дату у пользователя и выводит отфильтрованный список поступлений.
#[allow(clippy::ptr_arg)]
pub(crate) fn run_date_filter(data: &mut Vec<GoodsReceipt>) {
    let mut raw_date: String = Default::default();
    print!("Введите дату: ");
    let _ = stdout().flush();
    let _ = stdin().read_line(&mut raw_date);
    let Ok(target) = NaiveDate::parse_from_str(raw_date.trim(), "%Y.%m.%d") else {
        println!("Несуществующая дата");
        return;
    };
    let mut found = filter_by_date(data, target).peekable();
    print_filtered(&mut found);
}

/// Форматирует и выводит в консоль элементы переданного итератора отфильтрованных записей.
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
