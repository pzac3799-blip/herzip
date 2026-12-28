//! Ordered JSON value, parser and serializers.
//!
//! This is a direct port of `swift/Sources/SkyfallCore/JSON.swift`. Objects
//! are stored as ordered member lists so duplicate keys, insertion order and
//! stable sorted-key output match the Swift implementation.

use crate::error::SkyfallError;

const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
const I64_MAX_EXCLUSIVE_F64: f64 = 9_223_372_036_854_775_808.0;
const ABS_BITS_MASK: u64 = 0x7fff_ffff_ffff_ffff;

/// A JSON value with Swift `JSONValue` semantics.
///
/// `Int` and `Number` are distinct variants, and objects retain their member
/// order (including duplicate keys), exactly as in the Swift reference.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    String(String),
    Int(i64),
    Number(f64),
    Bool(bool),
    Null,
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    /// Returns the string value, if this value is a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    /// Returns the boolean value, if this value is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// Returns the numeric value as `f64` (Swift `doubleValue`).
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            Self::Int(value) => Some(*value as f64),
            _ => None,
        }
    }

    /// Returns the numeric value as `i64` (Swift `intValue`).
    ///
    /// A floating-point value must be finite, integral and in `i64` range.
    /// The Swift reference traps when converting infinite or out-of-range
    /// values to `Int`; returning `None` keeps this method total.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            Self::Number(value) => {
                if !value.is_finite() {
                    return None;
                }
                if (value.to_bits() & ABS_BITS_MASK) == 0 {
                    return Some(0);
                }
                if value.round().to_bits() != value.to_bits() {
                    return None;
                }
                if (I64_MIN_F64..I64_MAX_EXCLUSIVE_F64).contains(value) {
                    Some(*value as i64)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Object member lookup: the first member with this key.
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(members) => members
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// Array element lookup; returns `None` when out of bounds or not an array.
    pub fn get_index(&self, index: usize) -> Option<&JsonValue> {
        match self {
            Self::Array(items) => items.get(index),
            _ => None,
        }
    }

    /// Returns the array items, if this value is an array.
    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    /// Returns the ordered object members, if this value is an object.
    pub fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            Self::Object(members) => Some(members),
            _ => None,
        }
    }
}

/// Compact serialization, matching Swift `JSON.stringify(_:sortedKeys:)`.
pub fn stringify(value: &JsonValue, sorted_keys: bool) -> String {
    let mut out = String::new();
    write_value(value, &mut out, sorted_keys, false, 0);
    out
}

/// Two-space pretty serialization, matching Swift
/// `JSON.prettyString(_:sortedKeys:)`.
pub fn pretty_string(value: &JsonValue, sorted_keys: bool) -> String {
    let mut out = String::new();
    write_value(value, &mut out, sorted_keys, true, 0);
    out
}

fn write_value(value: &JsonValue, out: &mut String, sorted: bool, pretty: bool, level: usize) {
    match value {
        JsonValue::String(text) => {
            out.push('"');
            escape_string(text, out);
            out.push('"');
        }
        JsonValue::Int(number) => out.push_str(&number.to_string()),
        JsonValue::Number(number) => write_f64(*number, out),
        JsonValue::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        JsonValue::Null => out.push_str("null"),
        JsonValue::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    push_indent(out, level + 1);
                }
                write_value(item, out, sorted, pretty, level + 1);
            }
            if pretty {
                out.push('\n');
                push_indent(out, level);
            }
            out.push(']');
        }
        JsonValue::Object(members) => {
            if members.is_empty() {
                out.push_str("{}");
                return;
            }
            let mut entries: Vec<&(String, JsonValue)> = members.iter().collect();
            if sorted {
                entries.sort_by(|a, b| a.0.cmp(&b.0));
            }
            write_object(&entries, out, sorted, pretty, level);
        }
    }
}

fn write_object(
    entries: &[&(String, JsonValue)],
    out: &mut String,
    sorted: bool,
    pretty: bool,
    level: usize,
) {
    out.push('{');
    let mut first = true;
    for entry in entries {
        let (key, item) = *entry;
        if !first {
            out.push(',');
        }
        first = false;
        if pretty {
            out.push('\n');
            push_indent(out, level + 1);
        }
        out.push('"');
        escape_string(key, out);
        out.push('"');
        out.push(':');
        if pretty {
            out.push(' ');
        }
        write_value(item, out, sorted, pretty, level + 1);
    }
    if pretty {
        out.push('\n');
        push_indent(out, level);
    }
    out.push('}');
}

fn push_indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

/// `serde_json`-style escaping: quote, backslash, the short control escapes,
/// and `\u00XX` (uppercase hex) for the remaining control characters.
fn escape_string(text: &str, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => {
                let code = ch as u32;
                out.push_str("\\u00");
                out.push(char::from(HEX[((code >> 4) & 0x0f) as usize]));
                out.push(char::from(HEX[(code & 0x0f) as usize]));
            }
            ch => out.push(ch),
        }
    }
}

/// Writes a double exactly as Swift's `String(Double)` does for finite values,
/// and as `null` for non-finite values (matching `JSON.swift`).
fn write_f64(value: f64, out: &mut String) {
    if !value.is_finite() {
        out.push_str("null");
        return;
    }
    if (value.to_bits() & ABS_BITS_MASK) == 0 {
        out.push_str(if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        });
        return;
    }
    if value.is_sign_negative() {
        out.push('-');
    }

    let magnitude = value.abs();
    let bits = magnitude.to_bits();
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    let fraction_bits = bits & ((1u64 << 52) - 1);
    let force_exponential = exponent_bits != 0 && {
        let binary_exponent = exponent_bits - 1075;
        binary_exponent > 1 || (binary_exponent == 1 && fraction_bits != 0)
    };

    // Rust's shortest round-trip digits match Swift's optimal decimal digits.
    let scientific = format!("{magnitude:e}");
    let (mantissa, exponent_text) = scientific
        .split_once('e')
        .expect("LowerExp output contains an exponent");
    let decimal_exponent: i32 = exponent_text
        .parse()
        .expect("LowerExp exponent is an integer");
    let digits = mantissa
        .chars()
        .filter(|&ch| ch != '.')
        .collect::<String>();
    let digits = digits.trim_end_matches('0');
    let digit_count = digits.len() as i32;

    if decimal_exponent < -4 || force_exponential {
        out.push(char::from(digits.as_bytes()[0]));
        if digit_count > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        if decimal_exponent < 0 {
            out.push('-');
        } else {
            out.push('+');
        }
        write_two_digit_exponent(decimal_exponent.unsigned_abs(), out);
    } else if decimal_exponent < 0 {
        out.push_str("0.");
        for _ in 0..(-decimal_exponent - 1) {
            out.push('0');
        }
        out.push_str(digits);
    } else if decimal_exponent + 1 < digit_count {
        let split = (decimal_exponent + 1) as usize;
        out.push_str(&digits[..split]);
        out.push('.');
        out.push_str(&digits[split..]);
    } else {
        out.push_str(digits);
        for _ in 0..(decimal_exponent + 1 - digit_count) {
            out.push('0');
        }
        out.push_str(".0");
    }
}

fn write_two_digit_exponent(exponent: u32, out: &mut String) {
    if exponent < 10 {
        out.push('0');
    }
    out.push_str(&exponent.to_string());
}

/// Parses JSON text exactly like Swift `JSON.parse(_:)`.
pub fn parse(text: &str) -> Result<JsonValue, SkyfallError> {
    let mut parser = Parser::new(text);
    let value = parser.parse_value()?;
    parser.skip_whitespace();
    if parser.index != parser.text.len() {
        return Err(SkyfallError::new(format!(
            "trailing JSON after value at offset {}",
            parser.index
        )));
    }
    Ok(value)
}

/// Returns `None` when `text` is not valid JSON.
pub fn parse_optional(text: &str) -> Option<JsonValue> {
    parse(text).ok()
}

struct Parser {
    text: Vec<char>,
    index: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            text: text.chars().collect(),
            index: 0,
        }
    }

    fn skip_whitespace(&mut self) {
        while self.index < self.text.len() && self.text[self.index].is_whitespace() {
            self.index += 1;
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, SkyfallError> {
        self.skip_whitespace();
        let Some(&ch) = self.text.get(self.index) else {
            return Err(SkyfallError::new("unexpected end of JSON"));
        };
        match ch {
            '{' => self.parse_object(),
            '[' => self.parse_array(),
            '"' => self.parse_string().map(JsonValue::String),
            't' => {
                self.expect("true")?;
                Ok(JsonValue::Bool(true))
            }
            'f' => {
                self.expect("false")?;
                Ok(JsonValue::Bool(false))
            }
            'n' => {
                self.expect("null")?;
                Ok(JsonValue::Null)
            }
            _ => self.parse_number(),
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), SkyfallError> {
        for expected in word.chars() {
            if self.index >= self.text.len() || self.text[self.index] != expected {
                return Err(SkyfallError::new(format!(
                    "expected {word} at offset {}",
                    self.index
                )));
            }
            self.index += 1;
        }
        Ok(())
    }

    fn parse_object(&mut self) -> Result<JsonValue, SkyfallError> {
        self.index += 1; // '{'
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.index < self.text.len() && self.text[self.index] == '}' {
            self.index += 1;
            return Ok(JsonValue::Object(members));
        }
        loop {
            self.skip_whitespace();
            if self.index >= self.text.len() || self.text[self.index] != '"' {
                return Err(SkyfallError::new(format!(
                    "expected object key at offset {}",
                    self.index
                )));
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.index >= self.text.len() || self.text[self.index] != ':' {
                return Err(SkyfallError::new(format!(
                    "expected ':' at offset {}",
                    self.index
                )));
            }
            self.index += 1;
            let value = self.parse_value()?;
            members.push((key, value));
            self.skip_whitespace();
            if self.index >= self.text.len() {
                return Err(SkyfallError::new("unterminated object"));
            }
            match self.text[self.index] {
                ',' => self.index += 1,
                '}' => {
                    self.index += 1;
                    return Ok(JsonValue::Object(members));
                }
                _ => {
                    return Err(SkyfallError::new(format!(
                        "expected ',' or '}}}}' at offset {}",
                        self.index
                    )));
                }
            }
        }
    }

    fn parse_array(&mut self) -> Result<JsonValue, SkyfallError> {
        self.index += 1; // '['
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.index < self.text.len() && self.text[self.index] == ']' {
            self.index += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let item = self.parse_value()?;
            items.push(item);
            self.skip_whitespace();
            if self.index >= self.text.len() {
                return Err(SkyfallError::new("unterminated array"));
            }
            match self.text[self.index] {
                ',' => self.index += 1,
                ']' => {
                    self.index += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => {
                    return Err(SkyfallError::new(format!(
                        "expected ',' or ']' at offset {}",
                        self.index
                    )));
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, SkyfallError> {
        self.index += 1; // opening quote
        let mut out = String::new();
        loop {
            if self.index >= self.text.len() {
                return Err(SkyfallError::new("unterminated string"));
            }
            let character = self.text[self.index];
            self.index += 1;
            if character == '"' {
                return Ok(out);
            }
            if character != '\\' {
                out.push(character);
                continue;
            }
            if self.index >= self.text.len() {
                return Err(SkyfallError::new("unterminated escape"));
            }
            let escape = self.text[self.index];
            self.index += 1;
            match escape {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    if self.index + 4 > self.text.len() {
                        return Err(SkyfallError::new("short \\u escape"));
                    }
                    let hex: String = self.text[self.index..self.index + 4].iter().collect();
                    let scalar_value = parse_u32_hex_swift_style(&hex).ok_or_else(|| {
                        SkyfallError::new(format!("bad \\u escape {hex}"))
                    })?;
                    self.index += 4;
                    let mut scalar = char::from_u32(scalar_value).unwrap_or('\u{FFFD}');
                    if (0xD800..=0xDBFF).contains(&scalar_value)
                        && self.index + 6 <= self.text.len()
                        && self.text[self.index] == '\\'
                        && self.text[self.index + 1] == 'u'
                    {
                        let low_hex: String =
                            self.text[self.index + 2..self.index + 6].iter().collect();
                        let low = parse_u32_hex_swift_style(&low_hex)
                            .filter(|low| (0xDC00..=0xDFFF).contains(low));
                        if let Some(low) = low {
                            let pair = 0x10000
                                + ((scalar_value - 0xD800) << 10)
                                + (low - 0xDC00);
                            if let Some(combined) = char::from_u32(pair) {
                                scalar = combined;
                            }
                            self.index += 6;
                        }
                    }
                    out.push(scalar);
                }
                other => {
                    return Err(SkyfallError::new(format!(
                        "unknown escape '\\{other}'"
                    )));
                }
            }
        }
    }

    fn parse_number(&mut self) -> Result<JsonValue, SkyfallError> {
        let start = self.index;
        if self.index < self.text.len()
            && (self.text[self.index] == '-' || self.text[self.index] == '+')
        {
            self.index += 1;
        }
        while self.index < self.text.len() {
            let character = self.text[self.index];
            if character.is_numeric()
                || character == '.'
                || character == 'e'
                || character == 'E'
                || character == '-'
                || character == '+'
            {
                self.index += 1;
            } else {
                break;
            }
        }
        let token: String = self.text[start..self.index].iter().collect();
        if token.is_empty() {
            return Err(SkyfallError::new(format!(
                "expected a value at offset {start}"
            )));
        }
        let has_float_marker =
            token.contains('.') || token.contains('e') || token.contains('E');
        let integer = if has_float_marker {
            None
        } else {
            parse_i64_decimal_swift_style(&token)
        };
        if let Some(integer) = integer {
            return Ok(JsonValue::Int(integer));
        }
        match parse_f64_swift_style(&token) {
            Some(value) => Ok(JsonValue::Number(value)),
            None => Err(SkyfallError::new(format!(
                "bad number '{token}' at offset {start}"
            ))),
        }
    }
}

/// Mirrors Swift's `Int(String)` / `_parseInteger` for radix 10.
fn parse_i64_decimal_swift_style(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let (negative, digits) = match *bytes.first()? {
        b'+' => (false, &bytes[1..]),
        b'-' => (true, &bytes[1..]),
        _ => (false, bytes),
    };
    if digits.is_empty() {
        return None;
    }
    let mut value: i64 = 0;
    for &byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        let digit = i64::from(byte - b'0');
        value = value.checked_mul(10)?;
        value = if negative {
            value.checked_sub(digit)?
        } else {
            value.checked_add(digit)?
        };
    }
    Some(value)
}

/// Mirrors Swift's `UInt32(String, radix: 16)` / `_parseInteger`, including
/// leading `+` and negative zero (`-000`). Any negative nonzero value
/// underflows the unsigned result and is rejected, as in Swift.
fn parse_u32_hex_swift_style(text: &str) -> Option<u32> {
    let bytes = text.as_bytes();
    let (negative, digits) = match *bytes.first()? {
        b'+' => (false, &bytes[1..]),
        b'-' => (true, &bytes[1..]),
        _ => (false, bytes),
    };
    if digits.is_empty() {
        return None;
    }
    let mut value: u32 = 0;
    for &byte in digits {
        let digit = match byte {
            b'0'..=b'9' => u32::from(byte - b'0'),
            b'A'..=b'F' => u32::from(byte - b'A' + 10),
            b'a'..=b'f' => u32::from(byte - b'a' + 10),
            _ => return None,
        };
        value = value.checked_mul(16)?;
        value = if negative {
            value.checked_sub(digit)?
        } else {
            value.checked_add(digit)?
        };
    }
    Some(value)
}

/// Swift's `Double(String)` for the decimal tokens the JSON scanner can form.
fn parse_f64_swift_style(token: &str) -> Option<f64> {
    if !token.is_ascii() {
        return None;
    }
    token.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(entries: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    #[test]
    fn serializes_scalars() {
        assert_eq!(stringify(&JsonValue::Null, false), "null");
        assert_eq!(stringify(&JsonValue::Bool(true), false), "true");
        assert_eq!(stringify(&JsonValue::Bool(false), false), "false");
        assert_eq!(stringify(&JsonValue::Int(0), false), "0");
        assert_eq!(stringify(&JsonValue::Int(-42), false), "-42");
        assert_eq!(
            stringify(&JsonValue::Int(i64::MAX), false),
            "9223372036854775807"
        );
        assert_eq!(
            stringify(&JsonValue::Int(i64::MIN), false),
            "-9223372036854775808"
        );
        assert_eq!(
            stringify(&JsonValue::String("hello".to_string()), false),
            "\"hello\""
        );
    }

    #[test]
    fn escapes_strings_like_swift() {
        let text = "\u{0000}\u{0001}\u{0007}\u{0008}\t\n\u{000b}\u{000c}\r\u{001f}\"\\/é中😀";
        let expected =
            "\"\\u0000\\u0001\\u0007\\b\\t\\n\\u000B\\f\\r\\u001F\\\"\\\\/é中😀\"";
        assert_eq!(
            stringify(&JsonValue::String(text.to_string()), false),
            expected
        );
    }

    #[test]
    fn pretty_printing_matches_swift() {
        let value = obj(vec![
            (
                "b",
                JsonValue::Array(vec![
                    JsonValue::Int(1),
                    JsonValue::Bool(true),
                    JsonValue::Null,
                ]),
            ),
            ("a", obj(vec![])),
        ]);
        assert_eq!(
            pretty_string(&value, false),
            "{\n  \"b\": [\n    1,\n    true,\n    null\n  ],\n  \"a\": {}\n}"
        );
        assert_eq!(
            pretty_string(&value, true),
            "{\n  \"a\": {},\n  \"b\": [\n    1,\n    true,\n    null\n  ]\n}"
        );
        assert_eq!(stringify(&obj(vec![]), false), "{}");
        assert_eq!(stringify(&JsonValue::Array(Vec::new()), false), "[]");
    }

    #[test]
    fn formats_doubles_like_swift_description() {
        let cases: &[(f64, &str)] = &[
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (1.0, "1.0"),
            (-1.0, "-1.0"),
            (1.5, "1.5"),
            (0.1, "0.1"),
            (0.5, "0.5"),
            (100.0, "100.0"),
            (1e-4, "0.0001"),
            (1e-5, "1e-05"),
            (1e-6, "1e-06"),
            (1e-7, "1e-07"),
            (1e15, "1000000000000000.0"),
            (1e16, "1e+16"),
            (1e17, "1e+17"),
            (9_007_199_254_740_992.0, "9007199254740992.0"),
            (9_007_199_254_740_994.0, "9.007199254740994e+15"),
            (18_014_398_509_481_984.0, "1.8014398509481984e+16"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
            (0.30000000000000004, "0.30000000000000004"),
            (1.2345678901234567, "1.2345678901234567"),
            (f64::INFINITY, "null"),
            (f64::NEG_INFINITY, "null"),
            (f64::NAN, "null"),
        ];
        for &(value, expected) in cases {
            assert_eq!(
                stringify(&JsonValue::Number(value), false),
                expected,
                "formatting {value:?}"
            );
        }
    }

    #[test]
    fn parses_valid_forms() {
        assert_eq!(parse("null").unwrap(), JsonValue::Null);
        assert_eq!(parse("true").unwrap(), JsonValue::Bool(true));
        assert_eq!(parse("false").unwrap(), JsonValue::Bool(false));
        assert_eq!(parse("+5").unwrap(), JsonValue::Int(5));
        assert_eq!(parse("007").unwrap(), JsonValue::Int(7));
        assert_eq!(parse("-0").unwrap(), JsonValue::Int(0));
        assert_eq!(parse("1.0").unwrap(), JsonValue::Number(1.0));
        assert_eq!(parse("1e2").unwrap(), JsonValue::Number(100.0));
        assert_eq!(parse(".5").unwrap(), JsonValue::Number(0.5));
        assert_eq!(parse("1.").unwrap(), JsonValue::Number(1.0));
        assert_eq!(
            parse("\"\\u0041\\u00e9\\u4e2d\"").unwrap(),
            JsonValue::String("Aé中".to_string())
        );
        assert_eq!(
            parse("\"\\uD83D\\uDE00\"").unwrap(),
            JsonValue::String("😀".to_string())
        );
        assert_eq!(
            parse("\"\\uD800\"").unwrap(),
            JsonValue::String("\u{FFFD}".to_string())
        );
        assert_eq!(
            parse("\"\\uD800\\u0041\"").unwrap(),
            JsonValue::String("\u{FFFD}A".to_string())
        );
        assert_eq!(
            parse("\"\\u-000\"").unwrap(),
            JsonValue::String("\u{0000}".to_string())
        );
        assert_eq!(
            parse("\"\\u+041\"").unwrap(),
            JsonValue::String("A".to_string())
        );
        assert_eq!(
            parse("\u{00a0}[ 1 , 2 ]\u{3000}").unwrap(),
            JsonValue::Array(vec![JsonValue::Int(1), JsonValue::Int(2)])
        );
    }

    #[test]
    fn preserves_object_order_duplicates_and_stable_sorting() {
        let value = parse(r#"{"b":1,"a":2,"b":3}"#).unwrap();
        assert_eq!(stringify(&value, false), r#"{"b":1,"a":2,"b":3}"#);
        assert_eq!(stringify(&value, true), r#"{"a":2,"b":1,"b":3}"#);
        assert_eq!(value.get("b"), Some(&JsonValue::Int(1)));
        assert_eq!(value.get_index(0), None);
    }

    #[test]
    fn parse_errors_match_swift_messages() {
        let cases: &[(&str, &str)] = &[
            ("", "unexpected end of JSON"),
            ("   ", "unexpected end of JSON"),
            ("tru", "expected true at offset 3"),
            ("truex", "trailing JSON after value at offset 4"),
            ("nil", "expected null at offset 1"),
            ("x", "expected a value at offset 0"),
            ("{", "expected object key at offset 1"),
            ("{\"a\" 1}", "expected ':' at offset 5"),
            ("{\"a\":1", "unterminated object"),
            ("{\"a\":1,}", "expected object key at offset 7"),
            ("{\"a\":1 x", "expected ',' or '}}' at offset 7"),
            ("{\"a\":1]}", "expected ',' or '}}' at offset 6"),
            ("{\"a\":}", "expected a value at offset 5"),
            ("[1,2", "unterminated array"),
            ("[1,]", "expected a value at offset 3"),
            ("[1 2]", "expected ',' or ']' at offset 2"),
            ("[", "unexpected end of JSON"),
            ("\"abc", "unterminated string"),
            ("\"abc\\", "unterminated escape"),
            ("\"\\x\"", "unknown escape '\\x'"),
            ("\"\\u12\"", "short \\u escape"),
            ("\"\\u12G4\"", "bad \\u escape 12G4"),
            ("1-2", "bad number '1-2' at offset 0"),
            ("1e", "bad number '1e' at offset 0"),
            ("1e+", "bad number '1e+' at offset 0"),
            ("--1", "bad number '--1' at offset 0"),
            ("1.2.3", "bad number '1.2.3' at offset 0"),
            ("1 2", "trailing JSON after value at offset 2"),
        ];
        for &(input, expected) in cases {
            let error = parse(input).expect_err("expected parse failure");
            assert_eq!(error.to_string(), expected, "input {input:?}");
            assert_eq!(error.message(), expected);
        }
    }

    #[test]
    fn accessor_semantics() {
        let value = parse(
            r#"{"s":"x","b":true,"i":2,"n":1.5,"whole":2.0,"negzero":-0.0,"arr":[10,20],"obj":{"k":"v"},"dup":1,"dup":2}"#,
        )
        .unwrap();
        assert_eq!(value.as_str(), None);
        assert_eq!(value.get("s").and_then(JsonValue::as_str), Some("x"));
        assert_eq!(value.get("b").and_then(JsonValue::as_bool), Some(true));
        assert_eq!(value.get("i").and_then(JsonValue::as_i64), Some(2));
        assert_eq!(value.get("n").and_then(JsonValue::as_i64), None);
        assert_eq!(value.get("whole").and_then(JsonValue::as_i64), Some(2));
        assert_eq!(value.get("negzero").and_then(JsonValue::as_i64), Some(0));
        assert_eq!(value.get("whole").and_then(JsonValue::as_f64), Some(2.0));
        assert_eq!(value.get("i").and_then(JsonValue::as_f64), Some(2.0));
        assert_eq!(
            value
                .get("arr")
                .and_then(JsonValue::as_array)
                .map(|items| items.len()),
            Some(2)
        );
        assert_eq!(
            value.get("arr").and_then(|v| v.get_index(1)),
            Some(&JsonValue::Int(20))
        );
        assert_eq!(value.get("arr").and_then(|v| v.get_index(2)), None);
        assert_eq!(
            value
                .get("obj")
                .and_then(JsonValue::as_object)
                .map(|members| members.len()),
            Some(1)
        );
        assert_eq!(value.get("dup"), Some(&JsonValue::Int(1)));
        assert_eq!(parse_optional("not json"), None);
        assert_eq!(
            parse_optional(" [1] "),
            Some(JsonValue::Array(vec![JsonValue::Int(1)]))
        );
    }

    #[test]
    fn equality_is_order_sensitive_and_type_exact() {
        assert_ne!(JsonValue::Int(1), JsonValue::Number(1.0));
        let ordered = obj(vec![
            ("a", JsonValue::Int(1)),
            ("b", JsonValue::Int(2)),
        ]);
        let reversed = obj(vec![
            ("b", JsonValue::Int(2)),
            ("a", JsonValue::Int(1)),
        ]);
        assert_ne!(ordered, reversed);
        assert_ne!(JsonValue::Number(f64::NAN), JsonValue::Number(f64::NAN));
    }

    #[test]
    fn ground_message_contract_matches_swift_test() {
        let value = obj(vec![
            (
                "content",
                JsonValue::Array(vec![
                    obj(vec![
                        (
                            "path",
                            JsonValue::String("/abs/screen.png".to_string()),
                        ),
                        ("type", JsonValue::String("image".to_string())),
                    ]),
                    obj(vec![
                        (
                            "text",
                            JsonValue::String("Point to the blue Search button.".to_string()),
                        ),
                        ("type", JsonValue::String("text".to_string())),
                    ]),
                ]),
            ),
            ("role", JsonValue::String("user".to_string())),
        ]);
        assert_eq!(
            stringify(&value, true),
            r#"{"content":[{"path":"/abs/screen.png","type":"image"},{"text":"Point to the blue Search button.","type":"text"}],"role":"user"}"#
        );
    }
}
