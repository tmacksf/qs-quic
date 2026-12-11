/// Ring implementation so we can do polynomial addition, subtraction, and multiplication within a
/// ring

pub struct Ring {
    pub q: i64,
    pub n: i64,
}

// A tree of polynomial equations
pub struct Polynomial {
    pub tree: Branch,
}

pub struct Branch {
    next: Option<Box<Branch>>,
    vals: Option<Equation>,
}

pub struct Equation {
    left: Poly,
    right: Poly,
}

pub struct Poly {
    constant: i64,
    exponent: i64,
}

impl Default for Poly {
    fn default() -> Self {
        Poly {
            exponent: 0,
            constant: 1,
        }
    }
}

impl Polynomial {
    pub fn reduce(&self, _ring: &Ring) -> Polynomial {
        loop {}
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation() {
        let result = Ring { n: 4, q: 100 };
        assert_eq!(result.n, 4);

        let indented = Equation {
            left: Poly {
                constant: 1,
                exponent: 3,
            },
            right: Poly {
                constant: 93,
                exponent: 1,
            },
        };

        // polynomial
    }
}
