use super::{EntityTag, Buffer};
use http::HeaderValue;

use core::fmt;

struct BytesFmt(bytes::BytesMut);

impl BytesFmt {
    #[inline]
    fn new() -> Self {
        Self(bytes::BytesMut::with_capacity(Buffer::capacity()))
    }

    #[inline]
    fn into_header(self) -> HeaderValue {
        //This is safe because we only modify buffer via fmt method which means it is valid utf-8
        unsafe {
            HeaderValue::from_maybe_shared_unchecked(self.0.freeze())
        }
    }
}

impl fmt::Write for BytesFmt {
    #[inline]
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

impl From<&EntityTag> for HeaderValue {
    #[inline]
    fn from(value: &EntityTag) -> Self {
        let mut header = BytesFmt::new();
        let _ = fmt::Write::write_fmt(&mut header, format_args!("{}", value));
        header.into_header()
    }
}

impl From<EntityTag> for HeaderValue {
    #[inline]
    fn from(value: EntityTag) -> Self {
        (&value).into()
    }
}
