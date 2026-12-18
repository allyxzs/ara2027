//! Minimal JSON parser/serializer (standard library only).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Valor::Texto(s) => s,
            _ => "",
        }
    }
    pub fn numero(&self) -> f64 {
        match self {
            Valor::Num(v) => *v,
            _ => 0.0,
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let v = valor(&bytes, &mut pos)?;
    pular(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err("trailing characters".into());
    }
    Ok(v)
}

fn pular(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn valor(b: &[char], pos: &mut usize) -> Result<Valor, String> {
    pular(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut mapa = BTreeMap::new();
            pular(b, pos);
            if b.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Valor::Objeto(mapa));
            }
            loop {
                let chave = match valor(b, pos)? {
                    Valor::Texto(s) => s,
                    _ => return Err("object key must be a string".into()),
                };
                pular(b, pos);
                if b.get(*pos) != Some(&':') {
                    return Err("expected ':'".into());
                }
                *pos += 1;
                let v = valor(b, pos)?;
                mapa.insert(chave, v);
                pular(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Valor::Objeto(mapa));
                    }
                    _ => return Err("expected ',' or '}'".into()),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut lista = Vec::new();
            pular(b, pos);
            if b.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Valor::Lista(lista));
            }
            loop {
                lista.push(valor(b, pos)?);
                pular(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Valor::Lista(lista));
                    }
                    _ => return Err("expected ',' or ']'".into()),
                }
            }
        }
        Some('"') => Ok(Valor::Texto(texto(b, pos)?)),
        Some('t') => literal(b, pos, "true", Valor::Bool(true)),
        Some('f') => literal(b, pos, "false", Valor::Bool(false)),
        Some('n') => literal(b, pos, "null", Valor::Nulo),
        Some(_) => numero(b, pos),
        None => Err("unexpected end".into()),
    }
}

fn literal(b: &[char], pos: &mut usize, palavra: &str, v: Valor) -> Result<Valor, String> {
    for c in palavra.chars() {
        if b.get(*pos) != Some(&c) {
            return Err(format!("invalid literal, expected {palavra}"));
        }
        *pos += 1;
    }
    Ok(v)
}

fn texto(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // opening quote
    let mut s = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("unterminated string".into()),
            Some('"') => {
                *pos += 1;
                return Ok(s);
            }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('u') => {
                        let hex: String = b.iter().skip(*pos + 1).take(4).collect();
                        let code = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "invalid unicode escape".to_string())?;
                        s.push(char::from_u32(code).unwrap_or('?'));
                        *pos += 4;
                    }
                    Some(c) => s.push(*c),
                    None => return Err("unterminated escape".into()),
                }
                *pos += 1;
            }
            Some(c) => {
                s.push(*c);
                *pos += 1;
            }
        }
    }
}

fn numero(b: &[char], pos: &mut usize) -> Result<Valor, String> {
    let inicio = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || "-+.eE".contains(b[*pos])) {
        *pos += 1;
    }
    let s: String = b[inicio..*pos].iter().collect();
    s.parse::<f64>().map(Valor::Num).map_err(|_| format!("invalid number {s}"))
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
