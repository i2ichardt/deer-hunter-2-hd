//! A cursor over a file's bytes that checks every read.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// Where in the file.
    pub at: usize,
    pub what: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} at byte {:#x}", self.what, self.at)
    }
}
impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, at: 0 }
    }
    pub fn at(&self) -> usize {
        self.at
    }
    pub fn left(&self) -> usize {
        self.data.len() - self.at
    }
    pub fn fail<T>(&self, what: impl Into<String>) -> Result<T> {
        Err(Error { at: self.at, what: what.into() })
    }
    pub fn seek(&mut self, to: usize) -> Result<()> {
        if to > self.data.len() {
            return self.fail(format!("points past the end of the file, to {to:#x}"));
        }
        self.at = to;
        Ok(())
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.left() {
            return self.fail(format!("needs {n} more bytes, {} are left", self.left()));
        }
        self.at += n;
        Ok(&self.data[self.at - n..self.at])
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.bytes(N)?.try_into().unwrap())
    }
    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }
    pub fn u16(&mut self) -> Result<u16> {
        self.array().map(u16::from_le_bytes)
    }
    pub fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }
    pub fn f32(&mut self) -> Result<f32> {
        self.array().map(f32::from_le_bytes)
    }
    pub fn f64(&mut self) -> Result<f64> {
        self.array().map(f64::from_le_bytes)
    }
    /// Text with its length in front, as MFC saves a CString.
    pub fn string(&mut self) -> Result<String> {
        let mut n = self.u8()? as usize;
        if n == 0xff {
            n = self.u16()? as usize;
            if n == 0xffff {
                n = self.u32()? as usize;
            }
        }
        self.text(n)
    }
    /// How many things follow in an MFC archive.
    pub fn archive_count(&mut self) -> Result<usize> {
        let n = self.u16()?;
        Ok(if n == 0xffff { self.u32()? as usize } else { n as usize })
    }
    pub fn magic(&mut self, m: &[u8; 4]) -> Result<()> {
        if self.array::<4>()? != *m {
            self.at -= 4;
            return self.fail(format!("isn't a {} file", m.escape_ascii()));
        }
        Ok(())
    }
    /// A number of things that each take at least `size` bytes: refused if they can't fit.
    pub fn count(&mut self, size: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        if n > self.left() / size {
            return self.fail(format!("a count of {n} is too large for the file"));
        }
        Ok(n)
    }
    /// Text of a known length, in the Windows Latin alphabet.
    pub fn text(&mut self, n: usize) -> Result<String> {
        Ok(self.bytes(n)?.iter().map(|&b| b as char).collect())
    }
    pub fn end(&self) -> Result<()> {
        if self.left() != 0 {
            return self.fail(format!("{} bytes are left over", self.left()));
        }
        Ok(())
    }
}
