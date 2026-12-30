//! Модуль определения типов ошибок синтаксического анализа и обработки входного потока.
use std::{fmt, io};

/// Перечисление возможных ошибок, возникающих при разборе и валидации строки поступления товара.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ParseError {
    /// Входная строка пуста или содержит только пробельные символы.
    EmptyLine,
    /// Указан неподдерживаемый идентификатор типа объекта (ожидается `Receipt` или `Поступление`).
    InvalidObjectType(String),
    /// Обнаружена непарная (незакрытая) двойная кавычка в строковом свойстве.
    UnclosedQuote,
    /// В строке отсутствует одно из обязательных свойств объекта.
    MissingField(&'static str),
    /// Одно из свойств объекта указано в строке более одного раза.
    DuplicateField(&'static str),
    /// Значение даты не соответствует формату `гггг.мм.дд` или не существует в календаре.
    InvalidCalendarDate(String),
    /// Значение количества не удалось преобразовать в целое неотрицательное число.
    InvalidQuantity(String),
    /// Наименование товара в кавычках пустое или состоит только из пробелов.
    EmptyProductName,
    /// Количество поступившего товара равно нулю.
    ZeroQuantity,
    /// После извлечения всех обязательных свойств в строке остались нераспознанные символы.
    UnexpectedToken(String),
    /// Ошибка чтения данных из входного потока (файла или стандартного ввода).
    Io(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLine => write!(f, "пустая строка"),
            Self::InvalidObjectType(t) => write!(f, "неизвестный тип объекта: '{t}'"),
            Self::UnclosedQuote => write!(f, "незакрытая кавычка в строковом свойстве"),
            Self::MissingField(field) => write!(f, "отсутствует обязательное свойство: {field}"),
            Self::DuplicateField(field) => write!(f, "дублирование свойства: {field}"),
            Self::InvalidCalendarDate(s) => {
                write!(f, "некорректная или несуществующая дата: '{s}'")
            }
            Self::InvalidQuantity(s) => write!(f, "некорректное количество товара: '{s}'"),
            Self::EmptyProductName => write!(f, "наименование товара не может быть пустым"),
            Self::ZeroQuantity => write!(f, "количество товара должно быть больше нуля"),
            Self::UnexpectedToken(tok) => write!(f, "лишние или нераспознанные данные: '{tok}'"),
            Self::Io(msg) => write!(f, "ошибка чтения потока: {msg}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<io::Error> for ParseError {
    fn from(err: io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

/// Ошибка обработки конкретной строки входного потока с указанием её порядкового номера.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LineError {
    /// Порядковый номер строки во входном потоке (начиная с 1).
    pub(crate) line: usize,
    /// Детальная причина ошибки разбора.
    pub(crate) error: ParseError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Строка {}: {}", self.line, self.error)
    }
}
