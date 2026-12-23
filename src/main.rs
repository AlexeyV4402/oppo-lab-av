use std::collections::HashMap;
use std::io::{Write, stdin, stdout};

use crate::menu::{MenuEntry, exit_app, load_from_console, load_from_file, print_receipts};
use crate::types::GoodsReceipt;

mod menu;
mod parser;
mod sort_filter;
mod types;
mod error;

fn print_menu(menu: &HashMap<String, MenuEntry>) {
    println!("Укажите режим работы:");
    for i in 1..=menu.len() {
        if let Some(item) = menu.get(&format!("{}", i)) {
            println!("{i}) {}", item.title);
        }
    }
}

fn main() {
    let items = [
        MenuEntry {
            title: "Ввод данных с файла",
            action: load_from_file,
        },
        MenuEntry {
            title: "Ввод данных с консоли",
            action: load_from_console,
        },
        MenuEntry {
            title: "Вывод данных",
            action: print_receipts,
        },
        MenuEntry {
            title: "Вывод с фильтром по дате",
            action: sort_filter::run_date_filter,
        },
        MenuEntry {
            title: "Отсортировать товары по количеству",
            action: sort_filter::sort_by_quantity,
        },
        MenuEntry {
            title: "Выход",
            action: exit_app,
        },
    ];
    let menu: HashMap<String, MenuEntry> = items
        .into_iter()
        .enumerate()
        .map(|(i, item)| (format!("{}", i + 1), item))
        .collect();

    let mut buf: String = Default::default();

    let mut data: Vec<GoodsReceipt> = Vec::with_capacity(16);

    loop {
        print_menu(&menu);
        print!("Ввод: ");
        stdout().flush().unwrap();
        buf.clear();
        stdin().read_line(&mut buf).unwrap();

        let input = buf.trim();
        match menu.get(input) {
            Some(entry) => {
                (entry.action)(&mut data);
            }
            None => {
                println!("Пункт меню не существует");
            }
        }
    }
}
