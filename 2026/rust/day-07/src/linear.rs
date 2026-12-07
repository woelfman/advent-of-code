//! Exact Gauss–Jordan elimination for sparse systems with two right-hand
//! sides (the x and y coordinates share every coefficient).

use std::collections::{BTreeMap, HashMap};

use bitvec::vec::BitVec;

use num_traits::{CheckedDiv, CheckedMul, CheckedSub, One, Zero};

/// An exact fraction. Every operation on it is checked, so values that
/// outgrow `i64` become [`Error::Overflow`] instead of a wrong answer.
pub type Ratio = num_rational::Ratio<i64>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A fraction outgrew `i64`.
    Overflow,
    /// The equations with these source IDs combine to `0 = something nonzero`.
    Contradiction(Vec<usize>),
}

/// `Σ coefficient·variable = rhs`, for each of the two right-hand sides.
#[derive(Debug, Clone, Default)]
pub struct Equation {
    pub terms: BTreeMap<usize, Ratio>,
    pub rhs: [Ratio; 2],
    /// Bit `i` is set if input equation `i` went into this one.
    pub sources: BitVec,
}

/// `a - factor · b`
fn sub_mul(a: Ratio, factor: Ratio, b: Ratio) -> Result<Ratio, Error> {
    factor
        .checked_mul(&b)
        .and_then(|fb| a.checked_sub(&fb))
        .ok_or(Error::Overflow)
}

impl Equation {
    /// `self -= factor · other`, dropping terms that cancel.
    fn subtract(&mut self, factor: Ratio, other: &Self) -> Result<(), Error> {
        for (&var, &c) in &other.terms {
            let entry = self.terms.entry(var).or_insert(Ratio::zero());
            *entry = sub_mul(*entry, factor, c)?;
            if entry.is_zero() {
                self.terms.remove(&var);
            }
        }
        for (r, &o) in self.rhs.iter_mut().zip(&other.rhs) {
            *r = sub_mul(*r, factor, o)?;
        }
        if self.sources.len() < other.sources.len() {
            self.sources.resize(other.sources.len(), false);
        }
        self.sources[..other.sources.len()] |= &other.sources[..];
        Ok(())
    }
}

/// A system in reduced row echelon form: each pivot variable's row mentions
/// no other pivot variable.
#[derive(Debug, Default)]
pub struct Reduced {
    rows: HashMap<usize, Equation>,
}

impl Reduced {
    /// Folds in one more equation, failing if it contradicts the ones so far.
    pub fn add(&mut self, mut eq: Equation) -> Result<(), Error> {
        let pivots: Vec<usize> = eq
            .terms
            .keys()
            .copied()
            .filter(|v| self.rows.contains_key(v))
            .collect();
        for var in pivots {
            let factor = eq.terms[&var];
            eq.subtract(factor, &self.rows[&var])?;
        }
        let Some((&var, &c)) = eq.terms.first_key_value() else {
            return if eq.rhs.iter().all(|r| r.is_zero()) {
                Ok(())
            } else {
                Err(Error::Contradiction(eq.sources.iter_ones().collect()))
            };
        };
        let scale = Ratio::one().checked_div(&c).ok_or(Error::Overflow)?;
        for t in eq.terms.values_mut().chain(&mut eq.rhs) {
            *t = t.checked_mul(&scale).ok_or(Error::Overflow)?;
        }
        for row in self.rows.values_mut() {
            if let Some(&factor) = row.terms.get(&var) {
                row.subtract(factor, &eq)?;
            }
        }
        self.rows.insert(var, eq);
        Ok(())
    }

    /// `var`'s values, if the equations pin it down completely.
    pub fn value(&self, var: usize) -> Option<[Ratio; 2]> {
        let row = self.rows.get(&var)?;
        (row.terms.len() == 1).then_some(row.rhs)
    }
}
