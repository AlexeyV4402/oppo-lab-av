use std::fmt;

use chrono::NaiveDate;

#[derive(Debug, Clone)]
pub(crate) struct GoodsReceipt {
    pub(crate) date: NaiveDate,
    pub(crate) product_name: String,
    pub(crate) quantity: u32,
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
