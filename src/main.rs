use std::fs::File;
use std::io::{BufReader, Write, stdin, stdout};

use crate::parser::process_input;
use crate::types::GoodsReceipt;

mod parser;
mod types;

fn main() {
    let mut buf: String = Default::default();

    let mut data: Vec<GoodsReceipt> = Vec::with_capacity(16);

    loop {
        println!("Укажите режим работы:");
        println!("1) Ввод данных с файла");
        println!("2) Ввод данных с консоли");
        println!("3) Вывод данных");
        println!("4) Выход");
        print!("Ввод: ");
        stdout().flush().unwrap();
        buf.clear();
        stdin().read_line(&mut buf).unwrap();

        match buf.trim() {
            "1" => {
                print!("Введите название файла: ");
                stdout().flush().unwrap();
                buf.clear();
                stdin().read_line(&mut buf).unwrap();
                let f: File = File::open(buf.trim()).unwrap();
                let reader = BufReader::new(f);
                data.extend(process_input(reader));
                println!("Данные загружены");
            }
            "2" => {
                println!("Введите данные (ввод пустой строки = конец):");
                data.extend(process_input(stdin().lock()));
            }
            "3" => {
                println!("Загруженные данные: ");
                data.iter().for_each(|receipt| println!("{}", receipt));
            }
            "4" => {
                return;
            }
            _ => {
                println!("Такой пункт меню отсутствует.");
                return;
            }
        }
    }
}
