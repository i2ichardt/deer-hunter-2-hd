//! Puts values together the way MFC's CArchive does, the opposite of [`crate::read`].

#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn u32s(&mut self, v: &[u32]) {
        v.iter().for_each(|&v| self.u32(v));
    }
    pub fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    /// A CString. Letters outside the Windows Latin alphabet become `?`.
    pub fn string(&mut self, s: &str) {
        let n = s.chars().count();
        if n < 0xff {
            self.0.push(n as u8);
        } else {
            self.0.push(0xff);
            if n < 0xfffe {
                self.u16(n as u16);
            } else {
                self.u16(0xffff);
                self.u32(n as u32);
            }
        }
        self.0.extend(s.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')));
    }
    /// How many things follow.
    pub fn count(&mut self, n: usize) {
        if n < 0xffff {
            self.u16(n as u16);
        } else {
            self.u16(0xffff);
            self.u32(n as u32);
        }
    }
    /// The tag in front of an object. `class` is the number of its class in the file, or None
    /// the first time, when the class is described.
    pub fn object(&mut self, class: Option<u16>, name: &str, schema: u16) {
        match class {
            Some(n) => self.u16(0x8000 | n),
            None => {
                self.u16(0xffff);
                self.u16(schema);
                self.u16(name.len() as u16);
                self.0.extend_from_slice(name.as_bytes());
            }
        }
    }
}
