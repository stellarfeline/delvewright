//! **Values copied by reference until one copy is written.**
//!
//! The assembled world and the plan are copied whole wherever a stage needs
//! one that differs in a few fields: a world per edit batch, a plan per world
//! judged. A field held [`Shared`] costs such a copy one reference; the first
//! write through a copy makes that copy its own, so no holder sees another's
//! writes. A [`Log`] is a list that only grows, whose copies share what was
//! listed when it was settled.
//!
//! Neither is seen by a reader: both read, compare, print and serialize as
//! what they hold.

use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// A `T` shared by every copy until one of them is written (the module docs).
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    pub fn new(v: T) -> Self {
        Shared(Arc::new(v))
    }

    /// Whether the two are one allocation: equal without a look.
    pub fn same(a: &Self, b: &Self) -> bool {
        Arc::ptr_eq(&a.0, &b.0)
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(Arc::clone(&self.0))
    }
}

impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl<T> From<T> for Shared<T> {
    fn from(v: T) -> Self {
        Shared::new(v)
    }
}

impl<T: Default> Default for Shared<T> {
    fn default() -> Self {
        Shared::new(T::default())
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: PartialEq> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        *self.0 == *other.0
    }
}

impl<T: Eq> Eq for Shared<T> {}

impl<T: serde::Serialize> serde::Serialize for Shared<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

impl<'a, T> IntoIterator for &'a Shared<Vec<T>> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, K, V> IntoIterator for &'a Shared<BTreeMap<K, V>> {
    type Item = (&'a K, &'a V);
    type IntoIter = std::collections::btree_map::Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// A list that only grows (the module docs): its copies share every entry it
/// held when it was made, and each keeps its own later ones.
#[derive(Clone)]
pub struct Log<T> {
    base: Arc<Vec<T>>,
    later: Vec<T>,
}

impl<T> Log<T> {
    pub fn push(&mut self, v: T) {
        self.later.push(v);
    }

    /// Every entry, in the order listed.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.base.iter().chain(&self.later)
    }

    pub fn len(&self) -> usize {
        self.base.len() + self.later.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> From<Vec<T>> for Log<T> {
    fn from(v: Vec<T>) -> Self {
        Log {
            base: Arc::new(v),
            later: Vec::new(),
        }
    }
}

impl<T> Default for Log<T> {
    fn default() -> Self {
        Vec::new().into()
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Log<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq> PartialEq for Log<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Log<T> {}

impl<T: serde::Serialize> serde::Serialize for Log<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = s.serialize_seq(Some(self.len()))?;
        for v in self.iter() {
            seq.serialize_element(v)?;
        }
        seq.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A copy is the same allocation until it is written, no holder sees
    /// another's write, and both forms read, compare and serialize as the
    /// plain value: a fingerprint of either is the plain value's.
    #[test]
    fn a_copy_is_shared_until_written_and_reads_as_the_plain_value() {
        let plain = vec![1u32, 2, 3];
        let a: Shared<Vec<u32>> = plain.clone().into();
        let mut b = a.clone();
        assert!(Shared::same(&a, &b));
        b.push(4);
        assert!(!Shared::same(&a, &b));
        assert_eq!((a.len(), b.len()), (3, 4));
        assert_ne!(a, b);

        let l: Log<u32> = plain.clone().into();
        let mut m = l.clone();
        m.push(4);
        assert_eq!((l.len(), m.len()), (3, 4));
        assert_eq!(m, Log::from(vec![1, 2, 3, 4]), "where it was cut is unseen");
        assert_eq!(m.iter().copied().collect::<Vec<_>>(), *b);
        assert!(Log::<u32>::default().is_empty());

        let print = |v: &dyn erased::Print| v.print();
        assert_eq!(print(&a), print(&plain));
        assert_eq!(print(&l), print(&plain));
        assert_eq!(print(&m), print(&*b));
        assert_eq!(format!("{m:?}"), format!("{:?}", *b));
    }

    /// The bench's own fingerprint of any value, by reference.
    mod erased {
        pub(super) trait Print {
            fn print(&self) -> [u8; 32];
        }
        impl<T: serde::Serialize> Print for T {
            fn print(&self) -> [u8; 32] {
                crate::compiler::check::fingerprint::of(self)
            }
        }
    }
}
