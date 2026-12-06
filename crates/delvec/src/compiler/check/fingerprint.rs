//! **A fact's fingerprint** (spec-0151 §10.2): the SHA-256 of a canonical
//! encoding of its value — sorted maps, no address, no time, no hash order.
//!
//! The encoding is produced by one derive macro over every field of the fact's
//! type: serde's `Serialize`, the derive the engine's documents already use,
//! read by the canonical encoder below. No fact's fingerprint is written by
//! hand. Every encoding is tagged, so two values of different shapes never
//! share bytes: each scalar carries its type, each string and sequence its
//! length, each struct its name and each field its name, each enum variant its
//! name and index. A map's entries are encoded each on its own and hashed in
//! the order of their encoded keys, so the order a map iterates in never
//! reaches the fingerprint.
//!
//! A field the derive skips (`#[serde(skip)]`, `skip_serializing`) or encodes
//! by hand (`serialize_with`, `with`) is a hole: a change to it leaves the
//! fingerprint where it was. `tests/it/proof_store.rs` lists every one with its
//! reason and reds on one it does not list (spec-0151 §15.2).

use serde::Serialize;
use serde::ser;
use sha2::{Digest, Sha256};

/// A fingerprint: 32 bytes of SHA-256.
pub type Print = [u8; 32];

/// The fingerprint of `value`.
pub fn of<T: Serialize + ?Sized>(value: &T) -> Print {
    let was = CANON.with(|d| d.replace(d.get() + 1));
    let mut c = Canon::default();
    let r = value.serialize(&mut c);
    CANON.with(|d| d.set(was));
    r.expect("the canonical encoding of a fact refuses no value");
    c.h.finalize().into()
}

thread_local! {
    /// How deep this thread is in the canonical encoder: a value serialized
    /// while it is above zero is being fingerprinted.
    static CANON: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// **The one hook** (spec-0152 §3): a value that keeps its own fingerprint —
/// a section store keeps its sections' — is read by the canonical encoder as
/// that fingerprint, a newtype `name` over its 32 bytes, and by every other
/// serializer as `plain` writes it. Nothing but [`of`] reads the fingerprint:
/// a serializer that is not the canonical encoder never meets it, whatever
/// thread it runs on, since the encoder is never human-readable and holds no
/// other serializer inside it.
///
/// # Errors
/// What `plain` returns.
pub fn kept_print<S: ser::Serializer>(
    s: S,
    name: &'static str,
    print: impl FnOnce() -> Print,
    plain: impl FnOnce(S) -> Result<S::Ok, S::Error>,
) -> Result<S::Ok, S::Error> {
    if !s.is_human_readable() && CANON.with(std::cell::Cell::get) > 0 {
        s.serialize_newtype_struct(name, &Bytes32(print()))
    } else {
        plain(s)
    }
}

/// A fingerprint, serialized as a byte string.
struct Bytes32([u8; 32]);

impl Serialize for Bytes32 {
    fn serialize<S: ser::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(&self.0)
    }
}

/// The fingerprint of a file's bytes: the encoding of a byte string,
/// hashed straight through.
pub fn of_bytes(bytes: &[u8]) -> Print {
    let mut c = Canon::default();
    c.tag(T_BYTES);
    c.len(bytes.len());
    c.h.update(bytes);
    c.h.finalize().into()
}

/// A fingerprint as 64 lowercase hex digits.
pub fn hex(p: &Print) -> String {
    p.iter().map(|b| format!("{b:02x}")).collect()
}

/// The canonical encoder: every value fed into one SHA-256.
#[derive(Default)]
struct Canon {
    h: Sha256,
}

/// The encoder never fails; serde asks for an error type all the same.
#[derive(Debug)]
pub struct Never(String);

impl std::fmt::Display for Never {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Never {}

impl ser::Error for Never {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Never(msg.to_string())
    }
}

// The tags, one per shape.
const T_BOOL: u8 = 1;
const T_I8: u8 = 2;
const T_I16: u8 = 3;
const T_I32: u8 = 4;
const T_I64: u8 = 5;
const T_I128: u8 = 6;
const T_U8: u8 = 7;
const T_U16: u8 = 8;
const T_U32: u8 = 9;
const T_U64: u8 = 10;
const T_U128: u8 = 11;
const T_F32: u8 = 12;
const T_F64: u8 = 13;
const T_CHAR: u8 = 14;
const T_STR: u8 = 15;
const T_BYTES: u8 = 16;
const T_NONE: u8 = 17;
const T_SOME: u8 = 18;
const T_UNIT: u8 = 19;
const T_UNIT_STRUCT: u8 = 20;
const T_UNIT_VARIANT: u8 = 21;
const T_NEWTYPE_STRUCT: u8 = 22;
const T_NEWTYPE_VARIANT: u8 = 23;
const T_SEQ: u8 = 24;
const T_TUPLE: u8 = 25;
const T_TUPLE_STRUCT: u8 = 26;
const T_TUPLE_VARIANT: u8 = 27;
const T_MAP: u8 = 28;
const T_STRUCT: u8 = 29;
const T_STRUCT_VARIANT: u8 = 30;
const T_ITEM: u8 = 31;
const T_END: u8 = 32;
const T_FIELD: u8 = 33;
const T_SKIPPED: u8 = 34;

impl Canon {
    fn tag(&mut self, t: u8) {
        self.h.update([t]);
    }
    fn len(&mut self, n: usize) {
        self.h.update((n as u64).to_le_bytes());
    }
    fn text(&mut self, s: &str) {
        self.len(s.len());
        self.h.update(s.as_bytes());
    }
    fn variant(&mut self, t: u8, name: &str, index: u32, variant: &str) {
        self.tag(t);
        self.text(name);
        self.h.update(index.to_le_bytes());
        self.text(variant);
    }
}

/// A sequence, tuple or struct being encoded into the one hash.
struct Seq<'a> {
    c: &'a mut Canon,
}

/// A map being encoded: each entry's key and value hashed on their own, then
/// fed in the order of the keys' fingerprints.
struct Map<'a> {
    c: &'a mut Canon,
    entries: Vec<(Print, Print)>,
    key: Option<Print>,
}

macro_rules! scalar {
    ($name:ident, $t:ty, $tag:expr) => {
        fn $name(self, v: $t) -> Result<(), Never> {
            self.tag($tag);
            self.h.update(v.to_le_bytes());
            Ok(())
        }
    };
}

impl<'a> ser::Serializer for &'a mut Canon {
    type Ok = ();
    type Error = Never;
    type SerializeSeq = Seq<'a>;
    type SerializeTuple = Seq<'a>;
    type SerializeTupleStruct = Seq<'a>;
    type SerializeTupleVariant = Seq<'a>;
    type SerializeMap = Map<'a>;
    type SerializeStruct = Seq<'a>;
    type SerializeStructVariant = Seq<'a>;

    fn serialize_bool(self, v: bool) -> Result<(), Never> {
        self.tag(T_BOOL);
        self.h.update([u8::from(v)]);
        Ok(())
    }
    scalar!(serialize_i8, i8, T_I8);
    scalar!(serialize_i16, i16, T_I16);
    scalar!(serialize_i32, i32, T_I32);
    scalar!(serialize_i64, i64, T_I64);
    scalar!(serialize_i128, i128, T_I128);
    scalar!(serialize_u8, u8, T_U8);
    scalar!(serialize_u16, u16, T_U16);
    scalar!(serialize_u32, u32, T_U32);
    scalar!(serialize_u64, u64, T_U64);
    scalar!(serialize_u128, u128, T_U128);
    fn serialize_f32(self, v: f32) -> Result<(), Never> {
        self.tag(T_F32);
        self.h.update(v.to_bits().to_le_bytes());
        Ok(())
    }
    fn serialize_f64(self, v: f64) -> Result<(), Never> {
        self.tag(T_F64);
        self.h.update(v.to_bits().to_le_bytes());
        Ok(())
    }
    fn serialize_char(self, v: char) -> Result<(), Never> {
        self.tag(T_CHAR);
        self.h.update(u32::from(v).to_le_bytes());
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<(), Never> {
        self.tag(T_STR);
        self.text(v);
        Ok(())
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), Never> {
        self.tag(T_BYTES);
        self.len(v.len());
        self.h.update(v);
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Never> {
        self.tag(T_NONE);
        Ok(())
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Never> {
        self.tag(T_SOME);
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Never> {
        self.tag(T_UNIT);
        Ok(())
    }
    fn serialize_unit_struct(self, name: &'static str) -> Result<(), Never> {
        self.tag(T_UNIT_STRUCT);
        self.text(name);
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
    ) -> Result<(), Never> {
        self.variant(T_UNIT_VARIANT, name, index, variant);
        Ok(())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Never> {
        self.tag(T_NEWTYPE_STRUCT);
        self.text(name);
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        v: &T,
    ) -> Result<(), Never> {
        self.variant(T_NEWTYPE_VARIANT, name, index, variant);
        v.serialize(self)
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Seq<'a>, Never> {
        self.tag(T_SEQ);
        Ok(Seq { c: self })
    }
    fn serialize_tuple(self, len: usize) -> Result<Seq<'a>, Never> {
        self.tag(T_TUPLE);
        self.len(len);
        Ok(Seq { c: self })
    }
    fn serialize_tuple_struct(self, name: &'static str, len: usize) -> Result<Seq<'a>, Never> {
        self.tag(T_TUPLE_STRUCT);
        self.text(name);
        self.len(len);
        Ok(Seq { c: self })
    }
    fn serialize_tuple_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Seq<'a>, Never> {
        self.variant(T_TUPLE_VARIANT, name, index, variant);
        self.len(len);
        Ok(Seq { c: self })
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Map<'a>, Never> {
        Ok(Map {
            c: self,
            entries: Vec::new(),
            key: None,
        })
    }
    fn serialize_struct(self, name: &'static str, _len: usize) -> Result<Seq<'a>, Never> {
        self.tag(T_STRUCT);
        self.text(name);
        Ok(Seq { c: self })
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Seq<'a>, Never> {
        self.variant(T_STRUCT_VARIANT, name, index, variant);
        Ok(Seq { c: self })
    }
    fn is_human_readable(&self) -> bool {
        false
    }
}

impl Seq<'_> {
    fn item<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        self.c.tag(T_ITEM);
        v.serialize(&mut *self.c)
    }
    fn field<T: Serialize + ?Sized>(&mut self, key: &str, v: &T) -> Result<(), Never> {
        self.c.tag(T_FIELD);
        self.c.text(key);
        v.serialize(&mut *self.c)
    }
    fn skipped(&mut self, key: &str) {
        self.c.tag(T_SKIPPED);
        self.c.text(key);
    }
    fn end(self) -> Result<(), Never> {
        self.c.tag(T_END);
        Ok(())
    }
}

impl ser::SerializeSeq for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        self.item(v)
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeTuple for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        self.item(v)
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeTupleStruct for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        self.item(v)
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeTupleVariant for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        self.item(v)
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeStruct for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), Never> {
        self.field(key, v)
    }
    fn skip_field(&mut self, key: &'static str) -> Result<(), Never> {
        self.skipped(key);
        Ok(())
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeStructVariant for Seq<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), Never> {
        self.field(key, v)
    }
    fn skip_field(&mut self, key: &'static str) -> Result<(), Never> {
        self.skipped(key);
        Ok(())
    }
    fn end(self) -> Result<(), Never> {
        Seq::end(self)
    }
}

impl ser::SerializeMap for Map<'_> {
    type Ok = ();
    type Error = Never;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Never> {
        self.key = Some(of(k));
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        let k = self
            .key
            .take()
            .ok_or_else(|| Never("a map value with no key before it".to_string()))?;
        self.entries.push((k, of(v)));
        Ok(())
    }
    fn end(mut self) -> Result<(), Never> {
        self.entries.sort_unstable();
        self.c.tag(T_MAP);
        self.c.len(self.entries.len());
        for (k, v) in &self.entries {
            self.c.h.update(k);
            self.c.h.update(v);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, HashMap};

    #[derive(Serialize)]
    struct A {
        x: u32,
        y: Option<String>,
    }
    #[derive(Serialize)]
    struct B {
        x: u32,
        y: Option<String>,
    }
    #[derive(Serialize)]
    enum E {
        One(u32),
        Two(u32),
    }

    #[test]
    fn equal_values_print_equal_and_unequal_differ() {
        let a = A {
            x: 1,
            y: Some("a".into()),
        };
        assert_eq!(
            of(&a),
            of(&A {
                x: 1,
                y: Some("a".into())
            })
        );
        assert_ne!(of(&a), of(&A { x: 1, y: None }));
        assert_ne!(
            of(&a),
            of(&A {
                x: 2,
                y: Some("a".into())
            })
        );
        // The struct's name is part of its print.
        assert_ne!(
            of(&a),
            of(&B {
                x: 1,
                y: Some("a".into())
            })
        );
        assert_ne!(of(&E::One(1)), of(&E::Two(1)));
        // Lengths keep concatenations apart.
        assert_ne!(
            of(&("ab".to_string(), "c".to_string())),
            of(&("a".to_string(), "bc".to_string()))
        );
        assert_ne!(of(&1u32), of(&1i32));
    }

    #[test]
    fn a_map_prints_the_same_whatever_order_it_iterates_in() {
        let mut h: HashMap<String, u32> = HashMap::new();
        let mut b: BTreeMap<String, u32> = BTreeMap::new();
        for i in 0..200 {
            h.insert(format!("k{i}"), i);
            b.insert(format!("k{i}"), i);
        }
        assert_eq!(of(&h), of(&b));
        b.insert("k7".into(), 8);
        assert_ne!(of(&h), of(&b));
    }
}
