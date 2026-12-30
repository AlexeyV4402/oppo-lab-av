//! Модуль организации консольного меню и базовых операций ввода-вывода.
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Write, stdin, stdout};
use std::process::exit;

use crate::error::LineError;
use crate::parser::process_input;
use crate::types::GoodsReceipt;

/// Хранилище пунктов консольного меню на базе хеш-таблицы [`HashMap`].
pub(crate) struct MenuStorage {
    /// Словарь соответствия строкового номера пункта меню и его описания [`MenuEntry`].
    pub(crate) hashmap: HashMap<String, MenuEntry>,
}

impl MenuStorage {
    /// Создаёт новое хранилище меню, автоматически нумеруя переданные пункты начиная с `1`.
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

    /// Возвращает ссылку на пункт меню по его строковому ключу `key`.
    pub(crate) fn get_entry(&self, key: &str) -> Option<&MenuEntry> {
        self.hashmap.get(key)
    }

    /// Возвращает общее количество зарегистрированных пунктов меню.
    pub(crate) fn len(&self) -> usize {
        self.hashmap.len()
    }
}

/// Описание отдельного пункта консольного меню.
#[derive(Clone)]
pub(crate) struct MenuEntry {
    /// Отображаемое текстовое название пункта меню.
    pub(crate) title: &'static str,
    /// Указатель на функцию-обработчик, вызываемую при выборе данного пункта.
    pub(crate) action: fn(&mut Vec<GoodsReceipt>),
}

impl MenuEntry {
    /// Создаёт новый пункт меню с указанным заголовком `title` и обработчиком `action`.
    pub(crate) fn new(title: &'static str, action: fn(&mut Vec<GoodsReceipt>)) -> Self {
        Self { title, action }
    }
}

/// Запрашивает у пользователя путь к файлу и загружает из него список поступлений.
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

/// Считывает записи о поступлениях из стандартного потока ввода (`stdin`) до пустой строки.
pub(crate) fn load_from_console(data: &mut Vec<GoodsReceipt>) {
    println!("Введите данные (пустая строка — конец ввода):");
    apply_results(process_input(stdin().lock(), true), data);
}

/// Выводит в стандартный поток вывода (`stdout`) все загруженные записи о поступлениях.
#[allow(clippy::ptr_arg)]
pub(crate) fn print_receipts(data: &mut Vec<GoodsReceipt>) {
    println!("Загруженные данные: ");
    data.iter().for_each(|receipt| println!("{}", receipt));
}

/// Завершает выполнение программы с кодом возврата `0`.
#[allow(clippy::ptr_arg)]
pub(crate) fn exit_app(_data: &mut Vec<GoodsReceipt>) {
    exit(0)
}

/// Обрабатывает результаты потокового разбора, добавляя корректные записи в `data`
/// и выводя диагностические сообщения для ошибочных строк.
fn apply_results(results: Vec<Result<GoodsReceipt, LineError>>, data: &mut Vec<GoodsReceipt>) {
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
