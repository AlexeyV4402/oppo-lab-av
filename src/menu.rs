use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Write, stdin, stdout};
use std::process::exit;

use crate::error::LineError;
use crate::parser::process_input;
use crate::types::GoodsReceipt;

pub(crate) struct MenuStorage {
    pub(crate) hashmap: HashMap<String, MenuEntry>
}

impl MenuStorage {
    pub(crate) fn new<I>(items: I) -> Self
    where
        I: IntoIterator<Item = MenuEntry>,
    {
        let entries = items
            .into_iter()
            .enumerate()
            .map(|(i, item)| ((i + 1).to_string(), item))
            .collect();
        Self { hashmap: entries }
    }

    pub(crate) fn get_entry(&self, key: &str) -> Option<&MenuEntry> {
        self.hashmap.get(key)
    }

    pub(crate) fn len(&self) -> usize {
        self.hashmap.len()
    }
}

#[derive(Clone)]
pub(crate) struct MenuEntry {
    pub(crate) title: &'static str,
    pub(crate) action: fn(&mut Vec<GoodsReceipt>),
}

impl MenuEntry {
    pub(crate) fn new(title: &'static str, action: fn(&mut Vec<GoodsReceipt>)) -> Self {
        Self {
            title,
            action,
        }
    }
}


pub(crate) fn load_from_file(data: &mut Vec<GoodsReceipt>) {
    let mut buf = String::new();
    print!("Введите название файла: ");
    let _ = stdout().flush();
    let _ = stdin().read_line(&mut buf);

    match File::open(buf.trim()) {
        Ok(file) => apply_results(process_input(BufReader::new(file), false), data),
        Err(err) => println!("Не удалось открыть файл: {err}"),
    }
}

pub(crate) fn load_from_console(data: &mut Vec<GoodsReceipt>) {
    println!("Введите данные (пустая строка — конец ввода):");
    apply_results(process_input(stdin().lock(), true), data);
}

pub(crate) fn print_receipts(data: &mut Vec<GoodsReceipt>) {
    println!("Загруженные данные: ");
    data.iter().for_each(|receipt| println!("{}", receipt));
}

pub(crate) fn exit_app(_data: &mut Vec<GoodsReceipt>) {
    exit(0)
}


fn apply_results(
    results: Vec<Result<GoodsReceipt, LineError>>,
    data: &mut Vec<GoodsReceipt>,
) {
    let mut loaded = 0;
    for res in results {
        match res {
            Ok(receipt) => {
                data.push(receipt);
                loaded += 1;
            }
            Err(err) => println!("Ошибка: {err}"),
        }
    }
    println!("Загружено корректных записей: {loaded}");
}
