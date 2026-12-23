use std::{fmt, io};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ParseError {
    EmptyLine,
    InvalidObjectType(String),
    UnclosedQuote,
    MissingField(&'static str),
    DuplicateField(&'static str),
    InvalidCalendarDate(String),
    InvalidQuantity(String),
    EmptyProductName,
    ZeroQuantity,
    UnexpectedToken(String),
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

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LineError {
    pub(crate) line: usize,
    pub(crate) error: ParseError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Строка {}: {}", self.line, self.error)
    }
}
