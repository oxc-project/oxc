//! A subset of [esquery](https://github.com/estools/esquery) selectors, matched against the
//! ESTree view in [`super::estree`].
//!
//! Supported: node types, `*`, attributes (`[a]`, `[a.b="x"]`, `[a!=x]`, `[a=/re/]`,
//! `[a!=/re/]`), `:not(...)`, `:matches(...)`, `:is(...)`, and the descendant (` `),
//! child (`>`), adjacent sibling (`+`) and general sibling (`~`) combinators.

use lazy_regex::Regex;
use oxc_semantic::NodeId;

use super::estree::{Tree, Value};

#[derive(Debug, Clone)]
pub enum Selector {
    /// `*`
    Wildcard,
    /// `FunctionDeclaration`
    Type(String),
    /// `[path op value]`
    Attribute { path: Vec<String>, test: Option<(bool, AttrValue)> },
    /// `:not(a, b)`
    Not(Vec<Selector>),
    /// `:matches(a, b)` / `:is(a, b)`
    Matches(Vec<Selector>),
    /// Several simple selectors on one node.
    Compound(Vec<Selector>),
    /// `a > b`, `a b`, `a + b`, `a ~ b`
    Relation(Box<Selector>, Combinator, Box<Selector>),
    /// A selector this subset does not support. It never matches.
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    Child,
    Descendant,
    Adjacent,
    Sibling,
}

#[derive(Debug, Clone)]
pub enum AttrValue {
    Literal(String),
    Regex(Regex),
}

/// Parse a selector list such as `A > B, C`.
pub fn parse(source: &str) -> Selector {
    let mut parser = Parser { chars: source.chars().collect(), pos: 0 };
    let Some(list) = parser.selector_list() else { return Selector::Unsupported };
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return Selector::Unsupported;
    }
    if list.len() == 1 {
        list.into_iter().next().unwrap_or(Selector::Unsupported)
    } else {
        Selector::Matches(list)
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_ws(&mut self) -> bool {
        let start = self.pos;
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
        self.pos > start
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn selector_list(&mut self) -> Option<Vec<Selector>> {
        let mut list = vec![];
        loop {
            self.skip_ws();
            list.push(self.complex()?);
            self.skip_ws();
            if !self.eat(',') {
                return Some(list);
            }
        }
    }

    fn complex(&mut self) -> Option<Selector> {
        let mut left = self.compound()?;
        loop {
            let had_ws = self.skip_ws();
            let combinator = match self.peek() {
                Some('>') => Combinator::Child,
                Some('+') => Combinator::Adjacent,
                Some('~') => Combinator::Sibling,
                Some(c) if had_ws && c != ',' && c != ')' => Combinator::Descendant,
                _ => return Some(left),
            };
            if combinator != Combinator::Descendant {
                self.pos += 1;
                self.skip_ws();
            }
            let right = self.compound()?;
            left = Selector::Relation(Box::new(left), combinator, Box::new(right));
        }
    }

    fn compound(&mut self) -> Option<Selector> {
        let mut parts = vec![];
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    parts.push(Selector::Wildcard);
                }
                Some('[') => parts.push(self.attribute()?),
                Some(':') => parts.push(self.pseudo()?),
                Some(c) if is_ident_char(c) => {
                    let name = self.identifier();
                    parts.push(Selector::Type(name));
                }
                _ => break,
            }
        }
        match parts.len() {
            0 => None,
            1 => parts.pop(),
            _ => Some(Selector::Compound(parts)),
        }
    }

    fn identifier(&mut self) -> String {
        let start = self.pos;
        while self.peek().is_some_and(is_ident_char) {
            self.pos += 1;
        }
        self.chars[start..self.pos].iter().collect()
    }

    fn attribute(&mut self) -> Option<Selector> {
        self.eat('[');
        self.skip_ws();
        let mut path = vec![self.identifier()];
        while self.eat('.') {
            path.push(self.identifier());
        }
        if path.iter().any(String::is_empty) {
            return None;
        }
        self.skip_ws();
        if self.eat(']') {
            return Some(Selector::Attribute { path, test: None });
        }
        let negated = self.eat('!');
        if !self.eat('=') {
            // `<`, `>`, `<=`, `>=` are not supported.
            self.skip_to(']');
            return Some(Selector::Unsupported);
        }
        self.skip_ws();
        let value = match self.peek()? {
            q @ ('"' | '\'') => {
                self.pos += 1;
                let mut value = String::new();
                loop {
                    let c = self.peek()?;
                    self.pos += 1;
                    if c == q {
                        break;
                    }
                    if c == '\\' {
                        value.push(self.peek()?);
                        self.pos += 1;
                    } else {
                        value.push(c);
                    }
                }
                AttrValue::Literal(value)
            }
            '/' => {
                self.pos += 1;
                let mut pattern = String::new();
                let mut in_class = false;
                loop {
                    let c = self.peek()?;
                    self.pos += 1;
                    match c {
                        '\\' => {
                            pattern.push(c);
                            pattern.push(self.peek()?);
                            self.pos += 1;
                            continue;
                        }
                        '[' => in_class = true,
                        ']' => in_class = false,
                        '/' if !in_class => break,
                        _ => {}
                    }
                    pattern.push(c);
                }
                let mut flags = String::new();
                while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                    flags.push(self.peek()?);
                    self.pos += 1;
                }
                let mut prefix = String::new();
                for flag in flags.chars() {
                    match flag {
                        'i' | 'm' | 's' => prefix.push(flag),
                        _ => {}
                    }
                }
                let pattern =
                    if prefix.is_empty() { pattern } else { format!("(?{prefix}){pattern}") };
                AttrValue::Regex(Regex::new(&pattern).ok()?)
            }
            _ => {
                // A bare name or a number, compared as a string.
                let start = self.pos;
                while self.peek().is_some_and(|c| c != ']' && !c.is_whitespace()) {
                    self.pos += 1;
                }
                AttrValue::Literal(self.chars[start..self.pos].iter().collect())
            }
        };
        self.skip_ws();
        if !self.eat(']') {
            return None;
        }
        Some(Selector::Attribute { path, test: Some((negated, value)) })
    }

    fn skip_to(&mut self, c: char) {
        while let Some(next) = self.peek() {
            self.pos += 1;
            if next == c {
                break;
            }
        }
    }

    fn pseudo(&mut self) -> Option<Selector> {
        self.eat(':');
        let name = self.identifier();
        match name.as_str() {
            "not" | "matches" | "is" => {
                self.skip_ws();
                if !self.eat('(') {
                    return None;
                }
                let list = self.selector_list()?;
                self.skip_ws();
                if !self.eat(')') {
                    return None;
                }
                Some(if name == "not" { Selector::Not(list) } else { Selector::Matches(list) })
            }
            _ => {
                if self.eat('(') {
                    let mut depth = 1;
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        match c {
                            '(' => depth += 1,
                            ')' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Some(Selector::Unsupported)
            }
        }
    }
}

fn is_ident_char(c: char) -> bool {
    !c.is_whitespace()
        && !matches!(
            c,
            '[' | ']'
                | ','
                | '('
                | ')'
                | ':'
                | '#'
                | '!'
                | '='
                | '>'
                | '<'
                | '~'
                | '+'
                | '.'
                | '*'
                | '"'
                | '\''
                | '/'
        )
}

impl Selector {
    pub fn matches(&self, tree: &Tree, id: NodeId) -> bool {
        match self {
            Selector::Wildcard => true,
            Selector::Type(name) => tree.type_name(id).eq_ignore_ascii_case(name),
            Selector::Attribute { path, test } => {
                let value = tree.path(id, path);
                match test {
                    None => !matches!(value, Value::Null | Value::Undefined),
                    Some((negated, AttrValue::Literal(literal))) => {
                        (value.to_js_string() == literal.as_str()) != *negated
                    }
                    Some((false, AttrValue::Regex(regex))) => {
                        matches!(&value, Value::Str(s) if regex.is_match(s))
                    }
                    Some((true, AttrValue::Regex(regex))) => !regex.is_match(&value.to_js_string()),
                }
            }
            Selector::Not(list) => !list.iter().any(|s| s.matches(tree, id)),
            Selector::Matches(list) => list.iter().any(|s| s.matches(tree, id)),
            Selector::Compound(parts) => parts.iter().all(|s| s.matches(tree, id)),
            Selector::Relation(left, combinator, right) => {
                if !right.matches(tree, id) {
                    return false;
                }
                match combinator {
                    Combinator::Child => tree.parent(id).is_some_and(|p| left.matches(tree, p)),
                    Combinator::Descendant => {
                        let mut current = tree.parent(id);
                        while let Some(p) = current {
                            if left.matches(tree, p) {
                                return true;
                            }
                            current = tree.parent(p);
                        }
                        false
                    }
                    Combinator::Adjacent => {
                        tree.prev_sibling(id).is_some_and(|p| left.matches(tree, p))
                    }
                    Combinator::Sibling => {
                        tree.prev_siblings(id).iter().any(|p| left.matches(tree, *p))
                    }
                }
            }
            Selector::Unsupported => false,
        }
    }
}
