use std::{fmt::Debug, fs, ops::Deref, str::FromStr};

pub fn input<T>(day: u8) -> T
where
    T: FromStr,
    T::Err: Debug,
{
    let path = format!("inputs/day{day:02}.txt");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path} nicht lesbar: {e}"));
    raw.replace("\r\n", "\n")
        .trim_end()
        .parse()
        .unwrap_or_else(|e| panic!("Parsen fehlgeschlagen: {e:?}"))
}

macro_rules! sep_wrapper {
    ($name:ident, $split:expr) => {
        #[derive(Debug, Clone)]
        pub struct $name<T>(pub Vec<T>);

        impl<T> Deref for $name<T> {
            type Target = Vec<T>;
            fn deref(&self) -> &Vec<T> { &self.0 }
        }

        impl<T: FromStr> FromStr for $name<T> {
            type Err = T::Err;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let split: fn(&str) -> Vec<&str> = $split;
                split(s)
                    .into_iter()
                    .map(|p| p.parse::<T>())
                    .collect::<Result<Vec<T>, _>>()
                    .map($name)
            }
        }
    };
}

sep_wrapper!(Lines,  |s| s.lines().collect());
sep_wrapper!(Blocks, |s| s.split("\n\n").collect());
sep_wrapper!(Words,  |s| s.split_whitespace().collect());
sep_wrapper!(Chars,  |s| s.matches(|c: char| !c.is_whitespace()).collect()); 
sep_wrapper!(Csv,    |s| s.split(',').map(str::trim).collect());
sep_wrapper!(Nums,   extract_numbers);

fn extract_numbers(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let is_neg = b[i] == b'-'
            && b.get(i + 1).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !b[i - 1].is_ascii_digit());
        if b[i].is_ascii_digit() || is_neg {
            let start = i;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(&s[start..i]);
        } else {
            i += 1;
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
}

impl FromStr for Grid {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rows: Vec<&[u8]> = s.lines().map(str::as_bytes).collect();
        Ok(Grid {
            width: rows.first().map_or(0, |r| r.len()),
            height: rows.len(),
            cells: rows.concat(),
        })
    }
}

impl Grid {
    pub fn get(&self, x: i64, y: i64) -> Option<u8> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        Some(self.cells[y as usize * self.width + x as usize])
    }
}