use std::collections::HashMap;

pub type Cyrillic = char;
pub type Latin = String;
pub type LatinStr = &'static str;

pub type Alphabet = HashMap<Cyrillic, LatinStr>;
