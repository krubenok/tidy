//! A private UTF-8 pipe for the .NET host. One formatter per worker, reused across files.
//! The four little-endian words are source length, width, indentation and flags.
//! A response is its byte length and text, or a reserved status with no payload.

use std::io::{self, Read, Write};
use tidy::csharp::{Formatter, Options};
use tidy::{Eol, Error};

const UNCHANGED: u32 = u32::MAX;
const DIAGNOSTICS: u32 = u32::MAX - 1;
const LIMIT: u32 = u32::MAX - 2;

fn main() -> io::Result<()> {
  let mut input = io::stdin().lock();
  let mut output = io::BufWriter::new(io::stdout().lock());
  let mut formatter = Formatter::default();
  let mut bytes = Vec::new();
  let mut header = [0; 16];
  while input.read(&mut header[..1])? != 0 {
    input.read_exact(&mut header[1..])?;
    let word = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
    let flags = word(12);
    let options = Options {
      width: word(4) as usize,
      tab_width: word(8) as usize,
      tabs: flags & 1 != 0,
      generated: flags & 2 != 0,
      eol: match flags & 12 {
        4 => Some(Eol::Lf),
        8 => Some(Eol::Crlf),
        _ => None,
      },
    };
    bytes.resize(word(0) as usize, 0);
    input.read_exact(&mut bytes)?;
    let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    let status = match formatter.format(text, &options) {
      Ok(result) if result == text => UNCHANGED,
      Ok(result) => {
        let size = i32::try_from(result.len()).map_err(io::Error::other)?;
        output.write_all(&size.to_le_bytes())?;
        output.write_all(result.as_bytes())?;
        output.flush()?;
        continue;
      }
      Err(Error::TooDeep) => LIMIT,
      Err(Error::Syntax { message, .. })
        if message == "C# preprocessor condition too complex to format" =>
      {
        LIMIT
      }
      Err(_) => DIAGNOSTICS,
    };
    output.write_all(&status.to_le_bytes())?;
    output.flush()?;
  }
  Ok(())
}
