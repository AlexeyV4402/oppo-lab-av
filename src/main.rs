//! Консольное приложение для учёта и анализа поступлений товаров (Вариант № 3).
//!
//! Обеспечивает загрузку данных из текстовых файлов и стандартного ввода,
//! валидацию входных строк с помощью регулярных выражений, а также сортировку и фильтрацию записей.

use std::io::{Write, stdin, stdout};

use crate::menu::{
    MenuEntry, MenuStorage, exit_app, load_from_console, load_from_file, print_receipts
};
use crate::types::GoodsReceipt;

mod error;
mod menu;
mod parser;
mod sort_filter;
mod types;

/// Выводит в консоль нумерованный список доступных пунктов меню из [`MenuStorage`].
fn print_menu(menu: &MenuStorage) {
    println!("Укажите режим работы:");
    for i in 1..=menu.len() {
        if let Some(item) = menu.get_entry(&i.to_string()) {
            println!("{i}) {}", item.title);
        }
    }
}

/// Точка входа в приложение: инициализирует меню и запускает основной цикл обработки команд.
fn main() {
    let items = [
        MenuEntry::new("Ввод данных с файла", load_from_file),
        MenuEntry::new("Ввод данных с консоли", load_from_console),
        MenuEntry::new("Вывод данных в консоль", print_receipts),
        MenuEntry::new("Вывод с фильтром по дате", sort_filter::run_date_filter),
        MenuEntry::new(
            "Отсортировать товары по количеству",
            sort_filter::sort_by_quantity,
        ),
        MenuEntry::new("Выход", exit_app),
    ];
    let menu = MenuStorage::new(items);

    let mut buf: String = Default::default();

    let mut data: Vec<GoodsReceipt> = Vec::with_capacity(16);

    loop {
        print_menu(&menu);
        print!("Ввод: ");
        let _ = stdout().flush();
        buf.clear();
        let _ = stdin().read_line(&mut buf);

        let input = buf.trim();
        match menu.get_entry(input) {
            Some(entry) => {
                (entry.action)(&mut data);
            }
            None => {
                println!("Пункт меню не существует");
            }
        }
    }
}
