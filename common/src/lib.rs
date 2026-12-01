use std::fs;
use std::io::Error;

pub fn read_in(path: &str) -> Result<Vec<String>, Error> {
        let contents = fs::read_to_string(path)?;

        Ok(contents.lines().map(String::from).collect())
}
