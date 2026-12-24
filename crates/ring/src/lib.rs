/// Ring implementation so we can do polynomial addition, subtraction, and multiplication within a
/// ring

pub struct Ring {
    pub q: i64,
    pub n: i64,
}

// A tree of polynomial equations
#[derive(Debug, PartialEq)]
pub struct Polynomial {
    vals: Vec<Monomial>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Monomial {
    coefficient: i64,
    exponent: i64,
}

impl Monomial {
    fn reduce(&self, ring: &Ring) -> Monomial {
        let mult = if (self.exponent / ring.n) % 2 == 0 {
            1
        } else {
            -1
        };
        Monomial {
            coefficient: (mult * self.coefficient).rem_euclid(ring.q),
            exponent: self.exponent % ring.n,
        }
    }
}

impl Default for Monomial {
    fn default() -> Self {
        Monomial {
            exponent: 0,
            coefficient: 1,
        }
    }
}

impl Polynomial {
    pub fn reduce(&self, ring: &Ring) -> Polynomial {
        // TOOD: use a map or something to combine like terms
        Polynomial {
            vals: self.vals.iter().map(|r| r.reduce(ring)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation() {
        let ring = Ring { n: 4, q: 100 };

        let intended = Polynomial {
            vals: vec![
                Monomial {
                    coefficient: 1,
                    exponent: 3,
                },
                Monomial {
                    coefficient: 93,
                    exponent: 1,
                },
            ],
        };
        let input = Polynomial {
            vals: vec![
                Monomial {
                    coefficient: 1,
                    exponent: 19,
                },
                Monomial {
                    coefficient: 7,
                    exponent: 5,
                },
            ],
        };
        let out = input.reduce(&ring);
        assert_eq!(out, intended);

        // let input = Equation {};

        // polynomial
    }
}
