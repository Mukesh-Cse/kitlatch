//! Pure comparison of a pinned layout with three independent sets of readings.
//! A match is evidence for an operator. This module has no release authority.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const POCKETS: usize = 6;

/// Declaration order is the physical reading order, independent of input order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Slot {
    A1,
    A2,
    A3,
    B1,
    B2,
    B3,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Sku(String);

impl TryFrom<String> for Sku {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if !(1..=32).contains(&value.len())
            || value.starts_with('-')
            || !value
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err("invalid SKU");
        }
        Ok(Self(value))
    }
}

#[derive(Debug)]
pub struct Reading {
    pub slot: Slot,
    pub sku: Sku,
}

#[derive(Debug)]
pub struct Inspection {
    pub recipe: Vec<Reading>,
    pub frames: [Vec<Reading>; 3],
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum InputError {
    IncompleteRecipe,
    DuplicateRecipeSlot { slot: Slot },
    DuplicateFrameSlot { slot: Slot, frame: u8 },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Matched,
    Hold,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Match,
    Mismatch,
    Unreadable,
    Unstable,
}

#[derive(Debug, Serialize)]
struct Evidence {
    slot: Slot,
    expected: Sku,
    readings: [Option<Sku>; 3],
    observed: Option<Sku>,
    status: Status,
}

#[derive(Debug, Default, Serialize)]
struct Counts {
    matched: usize,
    mismatched: usize,
    uncertain: usize,
}

#[derive(Debug, Serialize)]
pub struct Assessment {
    outcome: Outcome,
    counts: Counts,
    possible_swap: Option<[Slot; 2]>,
    slots: Vec<Evidence>,
}

impl Assessment {
    pub fn outcome(&self) -> &Outcome {
        &self.outcome
    }
}

// Reject duplicates before they can overwrite a conflicting read.
// A missing frame number denotes the recipe. Frame numbers are one-based.
fn by_slot(rows: Vec<Reading>, frame: Option<u8>) -> Result<BTreeMap<Slot, Sku>, InputError> {
    let mut index = BTreeMap::new();
    for Reading { slot, sku } in rows {
        if index.insert(slot, sku).is_some() {
            return Err(match frame {
                None => InputError::DuplicateRecipeSlot { slot },
                Some(frame) => InputError::DuplicateFrameSlot { slot, frame },
            });
        }
    }
    Ok(index)
}

fn compare(slot: Slot, expected: Sku, readings: [Option<Sku>; 3]) -> Evidence {
    let (observed, status) = match &readings {
        [Some(a), Some(b), Some(c)] if a == b && b == c => {
            let status = if a == &expected {
                Status::Match
            } else {
                Status::Mismatch
            };
            (Some(a.clone()), status)
        }
        [Some(_), Some(_), Some(_)] => (None, Status::Unstable),
        _ => (None, Status::Unreadable),
    };
    Evidence {
        slot,
        expected,
        readings,
        observed,
        status,
    }
}

fn possible_swap(slots: &[Evidence]) -> Option<[Slot; 2]> {
    // Count all exceptions, including unknowns. A third problem makes a hint misleading.
    let mut issues = slots.iter().filter(|s| s.status != Status::Match);
    let a = issues.next()?;
    let b = issues.next()?;
    if issues.next().is_none()
        && a.observed.as_ref() == Some(&b.expected)
        && b.observed.as_ref() == Some(&a.expected)
    {
        Some([a.slot, b.slot])
    } else {
        None
    }
}

/// Compare by physical position, consuming the request without retaining it.
///
/// # Errors
/// Returns an input error if an address repeats or the recipe is incomplete.
/// A partial observation is valid and produces a hold.
pub fn assess(input: Inspection) -> Result<Assessment, InputError> {
    let recipe = by_slot(input.recipe, None)?;
    if recipe.len() != POCKETS {
        return Err(InputError::IncompleteRecipe);
    }
    let [first, second, third] = input.frames;
    let mut frames = [
        by_slot(first, Some(1))?,
        by_slot(second, Some(2))?,
        by_slot(third, Some(3))?,
    ];

    let mut counts = Counts::default();
    let mut slots = Vec::with_capacity(POCKETS);
    for (slot, expected) in recipe {
        let readings = frames.each_mut().map(|frame| frame.remove(&slot));
        let evidence = compare(slot, expected, readings);
        match evidence.status {
            Status::Match => counts.matched += 1,
            Status::Mismatch => counts.mismatched += 1,
            Status::Unreadable | Status::Unstable => counts.uncertain += 1,
        }
        slots.push(evidence);
    }

    Ok(Assessment {
        outcome: if counts.matched == POCKETS {
            Outcome::Matched
        } else {
            Outcome::Hold
        },
        counts,
        possible_swap: possible_swap(&slots),
        slots,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_read_combinations_follow_the_policy() {
        let expected = Sku("6202-2RS".into());
        let other = Sku("6202-ZZ".into());
        let values = [None, Some(expected.clone()), Some(other.clone())];
        for i in 0..3 {
            for j in 0..3 {
                for k in 0..3 {
                    let reads = [i, j, k].map(|n| values[n].clone());
                    let evidence = compare(Slot::A2, expected.clone(), reads);
                    let status = match (i, j, k) {
                        (0, _, _) | (_, 0, _) | (_, _, 0) => Status::Unreadable,
                        (1, 1, 1) => Status::Match,
                        (2, 2, 2) => Status::Mismatch,
                        _ => Status::Unstable,
                    };
                    assert_eq!(
                        evidence.observed.is_some(),
                        matches!(status, Status::Match | Status::Mismatch)
                    );
                    assert_eq!(evidence.status, status);
                }
            }
        }
    }

    #[test]
    fn sku_validation_never_trims_or_rewrites_an_identifier() {
        for invalid in [
            "",
            "-CAP",
            "6202-Zz",
            "S EAL",
            " CAP",
            "CAP\n",
            "Ä",
            "１",
            "A/B",
            &"X".repeat(33),
        ] {
            assert!(Sku::try_from(invalid.to_owned()).is_err());
        }
        for valid in ["0", "6202-2RS", "B", &"Z".repeat(32)] {
            assert_eq!(Sku::try_from(valid.to_owned()), Ok(Sku(valid.to_owned())));
        }
    }
}
