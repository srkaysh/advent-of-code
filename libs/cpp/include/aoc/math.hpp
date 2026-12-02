#pragma once

#include "grid.hpp"

#include <cstdint>
#include <numeric>
#include <optional>
#include <span>
#include <tuple>
#include <utility>

namespace aoc {

__extension__ using i128 = __int128;
__extension__ using u128 = unsigned __int128;

[[nodiscard]] constexpr int64_t gcd(int64_t a, int64_t b) noexcept {
    return std::gcd(a, b);
}

[[nodiscard]] constexpr int64_t lcm(int64_t a, int64_t b) noexcept {
    return std::lcm(a, b);
}

[[nodiscard]] constexpr std::tuple<i128, i128, i128> ext_gcd(i128 a, i128 b) noexcept {
    if (b == 0) return {a, 1, 0};
    auto [g, x1, y1] = ext_gcd(b, a % b);
    return {g, y1, x1 - (a / b) * y1};
}

[[nodiscard]] constexpr int64_t mod_euclid(i128 a, i128 m) noexcept {
    i128 r = a % m;
    if (r < 0) r += (m < 0 ? -m : m);
    return static_cast<int64_t>(r);
}

[[nodiscard]] constexpr std::optional<int64_t> mod_inv(int64_t a, int64_t m) noexcept {
    auto [g, x, _] = ext_gcd(a, m);
    if (g != 1 && g != -1) return std::nullopt;
    return mod_euclid(x * g, m);
}

[[nodiscard]] constexpr uint64_t mod_pow(uint64_t base, uint64_t exp, uint64_t mod) noexcept {
    if (mod == 1) return 0;
    u128 res = 1;
    u128 b = base % mod;
    while (exp > 0) {
        if (exp & 1ULL) res = (res * b) % mod;
        b = (b * b) % mod;
        exp >>= 1U;
    }
    return static_cast<uint64_t>(res);
}

[[nodiscard]] inline std::optional<std::pair<int64_t, int64_t>> crt(
    std::span<const std::pair<int64_t, int64_t>> congruences) noexcept {
    i128 r1 = 0;
    i128 m1 = 1;
    for (auto [rem, mod] : congruences) {
        if (mod <= 0) return std::nullopt;
        i128 m2 = mod;
        i128 r2 = ((rem % m2) + m2) % m2;
        auto [g, s, _] = ext_gcd(m1, m2);
        i128 diff = r2 - r1;
        if (diff % g != 0) return std::nullopt;
        i128 lcm_m = (m1 / g) * m2;
        i128 m2g = m2 / g;
        i128 step = (((diff / g) * s) % m2g + m2g) % m2g;
        r1 = ((r1 + m1 * step) % lcm_m + lcm_m) % lcm_m;
        m1 = lcm_m;
    }
    return std::make_pair(static_cast<int64_t>(r1), static_cast<int64_t>(m1));
}

[[nodiscard]] inline int64_t shoelace_area2(std::span<const Vec2> vertices) noexcept {
    if (vertices.size() < 3) return 0;
    i128 sum = 0;
    for (size_t i = 0; i < vertices.size(); ++i) {
        Vec2 a = vertices[i];
        Vec2 b = vertices[(i + 1) % vertices.size()];
        sum += static_cast<i128>(a.x) * b.y - static_cast<i128>(b.x) * a.y;
    }
    return static_cast<int64_t>(sum < 0 ? -sum : sum);
}

[[nodiscard]] constexpr int64_t interior_lattice_points(int64_t area2, int64_t boundary) noexcept {
    return (area2 - boundary) / 2 + 1;
}

}  // namespace aoc
