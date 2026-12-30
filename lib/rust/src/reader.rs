use crate::prelude::*;
use std::env;
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct Cli {
    file_name: String,
}

impl Cli {
    fn parse() -> Self {
        let test = match env::args().nth(1) {
            None => false,
            Some(value) => value == "--test",
        };
        let file_name = if test { "sample.txt" } else { "data.txt" };
        Self {
            file_name: file_name.to_string(),
        }
    }

    fn file_path(&self) -> String {
        let (year, day) = Self::get_year_day();
        format!("data/{year}/{day}/{}", self.file_name)
    }

    fn get_year_day() -> (String, String) {
        let path = env::current_exe().unwrap();
        let binary = path.file_name().unwrap().to_str().unwrap();
        let parts: Vec<&str> = binary.split('_').collect();
        (parts[1].into(), parts[2].into())
    }
}

#[derive(Debug)]
pub struct Reader {
    path: PathBuf,
}

impl Default for Reader {
    fn default() -> Self {
        Self::new(Cli::parse().file_path())
    }
}

impl Reader {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().into(),
        }
    }

    pub fn parse<T: FromStr<Err: Debug>>(&self) -> T {
        self.read().parse().unwrap()
    }

    pub fn lines<T: FromStr<Err: Debug>>(&self) -> Vec<T> {
        self.read().lines().map(|s| s.parse().unwrap()).collect()
    }

    pub fn groups<T: FromStr<Err: Debug>>(&self) -> Vec<T> {
        self.read()
            .split("\n\n")
            .map(|s| s.parse().unwrap())
            .collect()
    }

    pub fn line<T: FromStr<Err: Debug>>(&self) -> T {
        self.lines().remove(0)
    }

    pub fn chars<T: FromChar>(&self) -> Vec<T> {
        self.line::<String>()
            .chars()
            .map(|ch| T::from_char(ch).unwrap())
            .collect()
    }

    pub fn csv<T: FromStr<Err: Debug>>(&self) -> Vec<T> {
        self.line::<String>()
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect()
    }

    fn read(&self) -> String {
        let mut input = fs::read_to_string(&self.path)
            .unwrap_or_else(|err| panic!("Could not read {}: {err}", self.path.display()));
        if input.ends_with('\n') {
            input.pop();
        }
        input
    }
}
