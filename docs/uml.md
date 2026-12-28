```mermaid
classDiagram
    class GoodsReceipt {
        +NaiveDate date
        +String product_name
        +u32 quantity
        +new(date, product_name, quantity) Result~GoodsReceipt, ParseError~
    }

    class MenuStorage {
        +HashMap~String, MenuEntry~ hashmap
        +new(items) MenuStorage
        +get_entry(key) Option~MenuEntry~
        +len() usize
    }

    class MenuEntry {
        +str title
        +fn(&mut Vec~GoodsReceipt~) action
        +new(title, action) MenuEntry
    }

    class PropertyRegexes {
        +Regex date
        +Regex name
        +Regex qty
    }

    class ParseError {
        <<enumeration>>
        EmptyLine
        InvalidObjectType: String:
        UnclosedQuote
        MissingField: str:
        DuplicateField: str:
        InvalidCalendarDate: String:
        InvalidQuantity: String: 
        EmptyProductName
        ZeroQuantity
        UnexpectedToken: String:
        Io: String:
    }

    class LineError {
        +usize line
        +ParseError error
    }

    class FromStr {
        <<interface>>
        +from_str(s) Result~Self, Err~
    }

    class Display {
        <<interface>>
        +fmt(f) Result
    }

    class Error {
        <<interface>>
    }

    FromStr <|.. GoodsReceipt : implements
    Display <|.. GoodsReceipt : implements
    Display <|.. ParseError : implements
    Error <|.. ParseError : implements
    Display <|.. LineError : implements

    MenuStorage "1" *-- "*" MenuEntry : contains
    MenuEntry ..> GoodsReceipt : processes
    LineError "1" *-- "1" ParseError : wraps
    GoodsReceipt ..> PropertyRegexes : uses
    GoodsReceipt ..> ParseError : returns
```