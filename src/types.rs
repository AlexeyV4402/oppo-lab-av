//! Модуль доменных моделей предметной области («Поступление товаров»).
use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;

use crate::error::ParseError;
use crate::parser::{extract_single, regexes};


/// Модель записи о поступлении товара на склад.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GoodsReceipt {
    /// Календарная дата поступления товара.
    pub(crate) date: NaiveDate,
    /// Наименование поступившего товара.
    pub(crate) product_name: String,
    /// Количество единиц поступившего товара.
    pub(crate) quantity: u32,
}

impl GoodsReceipt {
    /// Создаёт новый экземпляр [`GoodsReceipt`] с проверкой бизнес-инвариантов.
    ///
    /// # Ошибки
    /// Возвращает [`ParseError::EmptyProductName`], если название товара пустое,
    /// или [`ParseError::ZeroQuantity`], если количество равно нулю.
    pub(crate) fn new(
        date: NaiveDate,
        product_name: String,
        quantity: u32,
    ) -> Result<Self, ParseError> {
        if product_name.trim().is_empty() {
            return Err(ParseError::EmptyProductName);
        }
        if quantity == 0 {
            return Err(ParseError::ZeroQuantity);
        }
        Ok(Self {
            date,
            product_name,
            quantity,
        })
    }
}

impl FromStr for GoodsReceipt {
    type Err = ParseError;

    /// Выполняет разбор текстового описания объекта в структуру [`GoodsReceipt`].
    ///
    /// Поддерживает произвольный порядок следования свойств (дата, название в кавычках, количество)
    /// после ключевого слова `Receipt` или `Поступление`.
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err(ParseError::EmptyLine);
        }

        // 1. Отделяем тип объекта
        let (obj_type, rest) = trimmed
            .split_once(char::is_whitespace)
            .ok_or_else(|| ParseError::InvalidObjectType(trimmed.to_string()))?;

        if !matches!(obj_type, "Receipt" | "Поступление") {
            return Err(ParseError::InvalidObjectType(obj_type.to_string()));
        }

        let mut tail = rest.to_string();
        if tail.matches('"').count() % 2 != 0 {
            return Err(ParseError::UnclosedQuote);
        }

        let re = regexes();
        let raw_name = extract_single(&re.name, &mut tail, "наименование товара")?;
        let raw_date = extract_single(&re.date, &mut tail, "дата")?;
        let raw_qty = extract_single(&re.qty, &mut tail, "количество")?;

        // 3. Проверяем, что в строке не осталось лишнего мусора или незакрытых кавычек
        let leftover = tail.trim();
        if !leftover.is_empty() {
            return Err(ParseError::UnexpectedToken(leftover.to_string()));
        }

        let date = NaiveDate::parse_from_str(&raw_date, "%Y.%m.%d")
            .map_err(|_| ParseError::InvalidCalendarDate(raw_date))?;
        let quantity = raw_qty
            .parse::<u32>()
            .map_err(|_| ParseError::InvalidQuantity(raw_qty))?;

        GoodsReceipt::new(date, raw_name, quantity)
    }
}

impl fmt::Display for GoodsReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Поступление | Дата: {} | Товар: \"{}\" | Кол-во: {} шт.",
            self.date.format("%Y.%m.%d"),
            self.product_name,
            self.quantity
        )
    }
}
