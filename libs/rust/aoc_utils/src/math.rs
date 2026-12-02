use crate::grid::Point;

#[inline]
pub const fn gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[inline]
pub const fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)).abs() * b.abs()
    }
}

/// Extended Euclidean algorithm returning `(g, x, y)` with `a * x + b * y == g`.
pub const fn ext_gcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x1, y1) = ext_gcd(b, a % b);
        (g, y1, x1 - (a / b) * y1)
    }
}

pub const fn mod_inv(a: i64, m: i64) -> Option<i64> {
    let (g, x, _) = ext_gcd(a, m);
    if g != 1 && g != -1 {
        None
    } else {
        Some((x * g).rem_euclid(m))
    }
}

pub const fn mod_pow(mut base: u128, mut exp: u128, modulus: u128) -> u128 {
    if modulus == 1 {
        return 0;
    }
    let mut res = 1u128;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base) % modulus;
        }
        base = (base * base) % modulus;
        exp >>= 1;
    }
    res
}

/// Solves a system of congruences `(remainder, modulus)` via Chinese Remainder Theorem.
/// Handles non-coprime moduli and returns `Some((x, lcm_mod))` with `0 <= x < lcm_mod`.
pub fn crt(congruences: &[(i64, i64)]) -> Option<(i64, i64)> {
    let mut r1: i128 = 0;
    let mut m1: i128 = 1;

    for &(rem, modulus) in congruences {
        if modulus <= 0 {
            return None;
        }
        let r2 = i128::from(rem).rem_euclid(i128::from(modulus));
        let m2 = i128::from(modulus);

        let (g, s, _) = ext_gcd_i128(m1, m2);
        let diff = r2 - r1;
        if diff % g != 0 {
            return None;
        }

        let lcm_m = (m1 / g) * m2;
        let step = ((diff / g) * s).rem_euclid(m2 / g);
        r1 = (r1 + m1 * step).rem_euclid(lcm_m);
        m1 = lcm_m;
    }

    Some((r1 as i64, m1 as i64))
}

const fn ext_gcd_i128(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x1, y1) = ext_gcd_i128(b, a % b);
        (g, y1, x1 - (a / b) * y1)
    }
}

/// Returns twice the unsigned polygon area via the Shoelace formula.
pub fn shoelace_area2(vertices: &[Point]) -> i64 {
    if vertices.len() < 3 {
        return 0;
    }
    let mut sum: i128 = 0;
    for i in 0..vertices.len() {
        let a = vertices[i];
        let b = vertices[(i + 1) % vertices.len()];
        sum += (a.x as i128) * (b.y as i128) - (b.x as i128) * (a.y as i128);
    }
    sum.abs() as i64
}

/// Computes interior integer lattice points from Pick's theorem given `2 * Area` and boundary points.
#[inline]
pub const fn interior_lattice_points(area2: i64, boundary_points: i64) -> i64 {
    (area2 - boundary_points) / 2 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_theory() {
        assert_eq!(gcd(24, -36), 12);
        assert_eq!(lcm(12, 18), 36);
        assert_eq!(mod_inv(3, 11), Some(4));
        assert_eq!(mod_inv(2, 4), None);
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(crt(&[(2, 3), (3, 5), (2, 7)]), Some((23, 105)));
        assert_eq!(crt(&[(1, 4), (3, 6)]), Some((9, 12)));
        assert_eq!(crt(&[(1, 4), (2, 6)]), None);
    }

    #[test]
    fn polygon_lattice() {
        // 3x3 square from (0,0) to (3,3): area = 9 (area2 = 18), boundary = 12, interior = 4
        let sq = [
            Point::new(0, 0),
            Point::new(3, 0),
            Point::new(3, 3),
            Point::new(0, 3),
        ];
        let a2 = shoelace_area2(&sq);
        assert_eq!(a2, 18);
        assert_eq!(interior_lattice_points(a2, 12), 4);
    }
}
