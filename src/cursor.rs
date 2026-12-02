use std::{
    cell::{RefCell, RefMut},
    io,
};

pub(crate) struct Cursor<'buf> {
    out: RefCell<&'buf mut String>,
    pending: RefCell<Vec<u8>>,
}

impl io::Write for &Cursor<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.pending.borrow_mut().extend_from_slice(buf);

        // A single `write` may end in the middle of a multi-byte character.
        // Keep the incomplete tail until the next call instead of erroring.
        loop {
            let pending = self.pending.borrow();
            match std::str::from_utf8(&pending) {
                Ok(text) => {
                    let text = text.to_owned();
                    drop(pending);
                    self.out.borrow_mut().push_str(&text);
                    self.pending.borrow_mut().clear();
                    break;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    if valid == 0 {
                        break;
                    }
                    let text = String::from_utf8_lossy(&pending[..valid]).into_owned();
                    drop(pending);
                    self.out.borrow_mut().push_str(&text);
                    self.pending.borrow_mut().drain(..valid);
                }
            }
        }

        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'buf> Cursor<'buf> {
    pub fn new(inner: &'buf mut String) -> Self {
        Self {
            out: RefCell::new(inner),
            pending: RefCell::new(Vec::new()),
        }
    }

    pub fn inner_mut(&self) -> RefMut<'_, &'buf mut String> {
        self.out.borrow_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn keeps_multibyte_characters_split_across_writes() {
        let mut out = String::new();
        let cursor = Cursor::new(&mut out);
        let bytes = "é".as_bytes();

        (&cursor).write_all(&bytes[..1]).unwrap();
        (&cursor).write_all(&bytes[1..]).unwrap();

        assert_eq!(out, "é");
    }
}
