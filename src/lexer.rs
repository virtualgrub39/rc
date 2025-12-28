use bigdecimal::BigDecimal;

#[derive(Debug)]
pub enum Token {
    Number(BigDecimal),
    String(String),
    Command(char),
}

pub struct Lexer {
    chars: Vec<char>,
    idx: usize,
}

impl Lexer {
    pub fn new(src: String) -> Self {
        Self {
            chars: src.chars().collect(),
            idx: 0,
        }
    }

    pub fn skip_whitespace(&mut self) {
        while self.idx < self.chars.len() && self.chars[self.idx].is_whitespace() {
            self.idx += 1;
        }
    }

    fn float_prefix_len(&self) -> Option<usize> {
        let mut idx = self.idx;
        let start = idx;

        if idx >= self.chars.len() {
            return None;
        }

        if self.chars[idx] == '-' || self.chars[idx] == '+' {
            idx += 1;
        }

        let digit_start = idx;

        while idx < self.chars.len() && self.chars[idx].is_ascii_digit() {
            idx += 1;
        }

        if idx < self.chars.len() && self.chars[idx] == '.' {
            idx += 1;
            while idx < self.chars.len() && self.chars[idx].is_ascii_digit() {
                idx += 1;
            }
        }

        if digit_start == idx || (digit_start + 1 == idx && self.chars[digit_start] == '.') {
            return None;
        }

        if idx < self.chars.len() && (self.chars[idx] == 'e' || self.chars[idx] == 'E') {
            idx += 1;
            if idx < self.chars.len() && (self.chars[idx] == '-' || self.chars[idx] == '+') {
                idx += 1;
            }
            while idx < self.chars.len() && self.chars[idx].is_ascii_digit() {
                idx += 1;
            }
        }

        Some(idx - start)
    }

    fn string_prefix_len(&self) -> Option<usize> {
        let mut idx = self.idx;

        if idx >= self.chars.len() || self.chars[idx] != '[' {
            return None;
        }

        idx += 1;

        while idx < self.chars.len() {
            if self.chars[idx] == ']' {
                idx += 1;
                return Some(idx - self.idx);
            }
            idx += 1;
        }

        None
    }

    pub fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace();
        if self.idx >= self.chars.len() {
            return None;
        }

        if let Some(float_len) = self.float_prefix_len() {
            let slice: String = self.chars[self.idx..self.idx + float_len].iter().collect();
            if let Ok(v) = slice.parse::<BigDecimal>() {
                self.idx += float_len;
                return Some(Token::Number(v));
            }
        }

        if let Some(string_len) = self.string_prefix_len() {
            let slice: String = self.chars[self.idx + 1..self.idx + string_len - 1]
                .iter()
                .collect();
            self.idx += string_len;
            return Some(Token::String(slice));
        }

        let c = self.chars[self.idx];
        self.idx += 1;
        Some(Token::Command(c))
    }

    pub fn next_char(&mut self) -> Option<char> {
        self.skip_whitespace();
        if self.idx >= self.chars.len() {
            return None;
        }

        let c = self.chars[self.idx];
        self.idx += 1;
        Some(c)
    }
}
