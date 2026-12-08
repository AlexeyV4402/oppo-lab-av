use std::{fmt};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Date {
    pub(crate) year: u16,
    pub(crate) month: u8,
    pub(crate) day: u8,
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}.{:02}.{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug)]
pub(crate) struct GoodsReceipt {
    pub(crate) date: Date,
    pub(crate) product_name: String,
    pub(crate) quantity: u32,
}

impl fmt::Display for GoodsReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Поступление | Дата: {} | Товар: \"{}\" | Кол-во: {} шт.",
            self.date, self.product_name, self.quantity
        )
    }
}
