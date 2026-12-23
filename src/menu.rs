use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Write, stdin, stdout};
use std::process::exit;

use crate::parser::process_input;
use crate::types::GoodsReceipt;

pub(crate) struct Menu {
    pub(crate) hashmap: HashMap<String, MenuEntry>
}

impl Menu {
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
    let mut buf: String = Default::default();
    print!("Введите название файла: ");
    stdout().flush().unwrap();
    buf.clear();
    stdin().read_line(&mut buf).unwrap();
    let f: File = File::open(buf.trim()).unwrap();
    let reader = BufReader::new(f);
    data.extend(process_input(reader));
    println!("Данные загружены");
}

pub(crate) fn load_from_console(data: &mut Vec<GoodsReceipt>) {
    println!("Введите данные (ввод пустой строки = конец):");
    data.extend(process_input(stdin().lock()));
}

pub(crate) fn print_receipts(data: &mut Vec<GoodsReceipt>) {
    println!("Загруженные данные: ");
    data.iter().for_each(|receipt| println!("{}", receipt));
}

pub(crate) fn exit_app(_data: &mut Vec<GoodsReceipt>) {
    exit(0)
}
