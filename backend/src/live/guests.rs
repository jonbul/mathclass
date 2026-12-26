//! Players without an account (cycle 52). A guest is only a random token: the browser keeps it in
//! the `mc_guest` cookie and the room its SHA-256, in memory, so both are worth nothing outside the room and
//! nothing is left when it closes.

use crate::auth::new_token;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

/// Number of a guest inside the room's tokens (not the member number).
pub type GuestId = u64;

/// Tokens that nobody plays with, per room.
pub const MAX_UNUSED: usize = 60;
/// Characters of a token (256 bits in hexadecimal).
const TOKEN_LEN: usize = 64;

type Hash = [u8; 32];

struct Token {
    id: GuestId,
    hash: Hash,
    issued: Instant,
}

/// The tokens of one room. `known`: guests who are, or were, members of it; they keep their token
/// while the room exists, the others for `ttl`.
#[derive(Default)]
pub struct Tokens {
    list: Vec<Token>,
    last: GuestId,
}

fn hash(token: &str) -> Hash {
    Sha256::digest(token.as_bytes()).into()
}

/// Takes the same time wherever the difference is.
fn same(a: &Hash, b: &Hash) -> bool {
    a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

impl Tokens {
    /// A new token for the cookie. The oldest unused one goes when there are too many.
    pub fn issue(&mut self, known: &HashSet<GuestId>, ttl: Duration, now: Instant) -> String {
        self.list
            .retain(|t| known.contains(&t.id) || now < t.issued + ttl);
        let unused = |t: &Token| !known.contains(&t.id);
        if self.list.iter().filter(|t| unused(t)).count() >= MAX_UNUSED {
            // In order of issue.
            if let Some(oldest) = self.list.iter().position(unused) {
                self.list.remove(oldest);
            }
        }
        let token = new_token();
        self.last += 1;
        self.list.push(Token {
            id: self.last,
            hash: hash(&token),
            issued: now,
        });
        token
    }

    /// The guest with this token, if it is still valid.
    pub fn find(
        &self,
        token: &str,
        known: &HashSet<GuestId>,
        ttl: Duration,
        now: Instant,
    ) -> Option<GuestId> {
        if token.len() != TOKEN_LEN {
            return None;
        }
        let h = hash(token);
        // Always through the whole list.
        self.list
            .iter()
            .fold(
                None,
                |found, t| if same(&t.hash, &h) { Some(t) } else { found },
            )
            .filter(|t| known.contains(&t.id) || now < t.issued + ttl)
            .map(|t| t.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TTL: Duration = Duration::from_secs(120);

    #[test]
    fn tokens_are_random_and_only_their_hash_is_kept() {
        let (mut a, mut b) = (Tokens::default(), Tokens::default());
        let (now, none) = (Instant::now(), HashSet::new());
        let (x, y) = (a.issue(&none, TTL, now), a.issue(&none, TTL, now));
        b.issue(&none, TTL, now);
        assert_ne!(x, y);
        assert_eq!(x.len(), TOKEN_LEN);
        assert_eq!(a.find(&x, &none, TTL, now), Some(1));
        assert_eq!(a.find(&y, &none, TTL, now), Some(2));
        assert_eq!(b.find(&x, &none, TTL, now), None, "another room");
        assert_eq!(hex::encode(a.list[0].hash), crate::auth::token_hash(&x));
        let kept = hex::encode(a.list[0].hash);
        let (short, long) = (&x[..63], format!("{x}0"));
        for bad in ["", short, &long, &x.to_uppercase(), &kept, &"0".repeat(64)] {
            assert_eq!(a.find(bad, &none, TTL, now), None, "{bad}");
        }
    }

    #[test]
    fn unused_tokens_expire_and_are_limited() {
        let mut t = Tokens::default();
        let now = Instant::now();
        let member = HashSet::from([1]);
        let first = t.issue(&HashSet::new(), TTL, now);
        let second = t.issue(&member, TTL, now);
        let later = now + TTL;
        assert_eq!(
            t.find(&second, &member, TTL, later - Duration::from_millis(1)),
            Some(2)
        );
        assert_eq!(t.find(&second, &member, TTL, later), None);
        assert_eq!(
            t.find(&first, &member, TTL, later),
            Some(1),
            "a member's stays"
        );

        let all: Vec<String> = (0..MAX_UNUSED)
            .map(|_| t.issue(&member, TTL, later))
            .collect();
        assert_eq!(t.list.len(), MAX_UNUSED + 1, "the expired one is gone");
        let one_more = t.issue(&member, TTL, later);
        assert_eq!(t.list.len(), MAX_UNUSED + 1);
        assert_eq!(
            t.find(&all[0], &member, TTL, later),
            None,
            "the oldest unused"
        );
        for token in [&first, &all[1], &one_more] {
            assert!(t.find(token, &member, TTL, later).is_some());
        }
    }
}
