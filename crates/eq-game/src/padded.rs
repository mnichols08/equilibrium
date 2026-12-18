//! Reading fixed-length arrays from a save made when they were shorter.
//!
//! Packs, vaults, relics and markets hold one number per resource, and a
//! character one proficiency per skill. Those lists grow as the game does:
//! a save written before a resource or skill was added holds a shorter
//! array. These readers take any array up to the length the game has now
//! and fill what is missing with nothing (zero, or a fresh proficiency).
//! An array longer than the game knows is still refused: the save is from
//! a newer game.

use core::fmt;
use core::marker::PhantomData;

use alloc::vec::Vec;

use serde::de::{Deserialize, Deserializer, Error, SeqAccess, Visitor};

struct Padded<T, const N: usize>(PhantomData<T>);

impl<'de, T: Deserialize<'de> + Default, const N: usize> Visitor<'de> for Padded<T, N> {
    type Value = [T; N];

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "an array of at most {N} elements")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut read = Vec::with_capacity(N);
        while let Some(element) = seq.next_element()? {
            if read.len() == N {
                return Err(A::Error::invalid_length(N + 1, &self));
            }
            read.push(element);
        }
        let mut read = read.into_iter();
        Ok(core::array::from_fn(|_| read.next().unwrap_or_default()))
    }
}

/// Reads an array of up to `N` elements, filling the rest with defaults.
pub fn array<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default, const N: usize>(deserializer: D) -> Result<[T; N], D::Error> {
    deserializer.deserialize_seq(Padded::<T, N>(PhantomData))
}

/// One array read padded, for use inside other types.
#[derive(Debug)]
pub struct Pad<T, const N: usize>(pub [T; N]);

impl<'de, T: Deserialize<'de> + Default, const N: usize> Deserialize<'de> for Pad<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        array(deserializer).map(Pad)
    }
}

/// Reads a list of `(key, array)` pairs, each array padded.
pub fn keyed<'de, D: Deserializer<'de>, K: Deserialize<'de>, T: Deserialize<'de> + Default, const N: usize>(
    deserializer: D,
) -> Result<Vec<(K, [T; N])>, D::Error> {
    let pairs: Vec<(K, Pad<T, N>)> = Vec::deserialize(deserializer)?;
    Ok(pairs.into_iter().map(|(key, Pad(array))| (key, array)).collect())
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Deserialize, Debug, PartialEq)]
    struct Pack {
        #[serde(deserialize_with = "super::array")]
        held: [u64; 4],
    }

    #[test]
    fn a_shorter_array_is_filled_out_and_a_longer_one_refused() {
        let old: Pack = serde_json::from_str(r#"{"held":[1,2]}"#).unwrap();
        assert_eq!(old.held, [1, 2, 0, 0]);
        let now: Pack = serde_json::from_str(r#"{"held":[1,2,3,4]}"#).unwrap();
        assert_eq!(now.held, [1, 2, 3, 4]);
        assert!(serde_json::from_str::<Pack>(r#"{"held":[1,2,3,4,5]}"#).is_err());
    }
}
