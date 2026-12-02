#pragma once

#include <algorithm>
#include <array>
#include <compare>
#include <cstdint>
#include <functional>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace aoc {

struct Vec2 {
    int64_t x = 0;
    int64_t y = 0;

    constexpr Vec2 operator+(Vec2 rhs) const noexcept { return {x + rhs.x, y + rhs.y}; }
    constexpr Vec2 operator-(Vec2 rhs) const noexcept { return {x - rhs.x, y - rhs.y}; }
    constexpr Vec2& operator+=(Vec2 rhs) noexcept { x += rhs.x; y += rhs.y; return *this; }
    constexpr Vec2& operator-=(Vec2 rhs) noexcept { x -= rhs.x; y -= rhs.y; return *this; }
    constexpr auto operator<=>(const Vec2&) const noexcept = default;

    [[nodiscard]] constexpr int64_t manhattan(Vec2 other) const noexcept {
        auto dx = x - other.x;
        auto dy = y - other.y;
        return (dx < 0 ? -dx : dx) + (dy < 0 ? -dy : dy);
    }
};

enum class Dir4 : uint8_t { North = 0, East = 1, South = 2, West = 3 };

inline constexpr std::array<Dir4, 4> kDirs4{Dir4::North, Dir4::East, Dir4::South, Dir4::West};
inline constexpr std::array<Vec2, 4> kDeltas4{{{0, -1}, {1, 0}, {0, 1}, {-1, 0}}};
inline constexpr std::array<Vec2, 8> kDeltas8{
    {{0, -1}, {1, -1}, {1, 0}, {1, 1}, {0, 1}, {-1, 1}, {-1, 0}, {-1, -1}}};

[[nodiscard]] constexpr Vec2 delta(Dir4 d) noexcept {
    return kDeltas4[static_cast<size_t>(d)];
}

[[nodiscard]] constexpr Dir4 turn_right(Dir4 d) noexcept {
    return static_cast<Dir4>((static_cast<uint8_t>(d) + 1) & 3U);
}

[[nodiscard]] constexpr Dir4 turn_left(Dir4 d) noexcept {
    return static_cast<Dir4>((static_cast<uint8_t>(d) + 3) & 3U);
}

[[nodiscard]] constexpr Dir4 opposite(Dir4 d) noexcept {
    return static_cast<Dir4>((static_cast<uint8_t>(d) + 2) & 3U);
}

[[nodiscard]] constexpr std::optional<Dir4> dir_from_char(char c) noexcept {
    switch (c) {
        case '^': case 'U': case 'u': case 'N': case 'n': return Dir4::North;
        case '>': case 'R': case 'r': case 'E': case 'e': return Dir4::East;
        case 'v': case 'V': case 'D': case 'd': case 'S': case 's': return Dir4::South;
        case '<': case 'L': case 'l': case 'W': case 'w': return Dir4::West;
        default: return std::nullopt;
    }
}

template <typename T>
class Grid {
public:
    size_t width = 0;
    size_t height = 0;
    std::vector<T> data;

    Grid() = default;
    Grid(size_t w, size_t h, const T& fill = T{}) : width(w), height(h), data(w * h, fill) {}

    template <typename Fn>
    static Grid from_lines(std::string_view input, Fn&& mapper) {
        std::vector<std::string_view> rows;
        size_t pos = 0;
        while (pos < input.size()) {
            size_t nl = input.find('\n', pos);
            if (nl == std::string_view::npos) nl = input.size();
            auto line = input.substr(pos, nl - pos);
            if (!line.empty() && line.back() == '\r') line.remove_suffix(1);
            if (!line.empty()) rows.push_back(line);
            pos = nl + 1;
        }
        size_t h = rows.size();
        size_t w = h > 0 ? rows[0].size() : 0;
        Grid g(w, h);
        for (size_t y = 0; y < h; ++y) {
            if (rows[y].size() != w) {
                throw std::runtime_error("Jagged grid row");
            }
            for (size_t x = 0; x < w; ++x) {
                g.data[y * w + x] = mapper(rows[y][x]);
            }
        }
        return g;
    }

    static Grid<char> from_chars(std::string_view input) {
        return Grid<char>::from_lines(input, [](char c) { return c; });
    }

    [[nodiscard]] bool in_bounds(Vec2 p) const noexcept {
        return p.x >= 0 && p.y >= 0 && static_cast<size_t>(p.x) < width &&
               static_cast<size_t>(p.y) < height;
    }

    [[nodiscard]] T& at(Vec2 p) {
        if (!in_bounds(p)) throw std::out_of_range("Grid point out of bounds");
        return data[static_cast<size_t>(p.y) * width + static_cast<size_t>(p.x)];
    }

    [[nodiscard]] const T& at(Vec2 p) const {
        if (!in_bounds(p)) throw std::out_of_range("Grid point out of bounds");
        return data[static_cast<size_t>(p.y) * width + static_cast<size_t>(p.x)];
    }

    [[nodiscard]] std::optional<Vec2> find(const T& target) const {
        for (size_t y = 0; y < height; ++y) {
            for (size_t x = 0; x < width; ++x) {
                if (data[y * width + x] == target) {
                    return Vec2{static_cast<int64_t>(x), static_cast<int64_t>(y)};
                }
            }
        }
        return std::nullopt;
    }

    [[nodiscard]] std::vector<Vec2> find_all(const T& target) const {
        std::vector<Vec2> out;
        for (size_t y = 0; y < height; ++y) {
            for (size_t x = 0; x < width; ++x) {
                if (data[y * width + x] == target) {
                    out.push_back(Vec2{static_cast<int64_t>(x), static_cast<int64_t>(y)});
                }
            }
        }
        return out;
    }

    [[nodiscard]] std::vector<Vec2> neighbors4(Vec2 p) const {
        std::vector<Vec2> out;
        out.reserve(4);
        for (Vec2 d : kDeltas4) {
            Vec2 n = p + d;
            if (in_bounds(n)) out.push_back(n);
        }
        return out;
    }

    [[nodiscard]] std::vector<Vec2> neighbors8(Vec2 p) const {
        std::vector<Vec2> out;
        out.reserve(8);
        for (Vec2 d : kDeltas8) {
            Vec2 n = p + d;
            if (in_bounds(n)) out.push_back(n);
        }
        return out;
    }

    [[nodiscard]] Grid rotate_cw() const {
        Grid out(height, width);
        for (size_t y = 0; y < height; ++y) {
            for (size_t x = 0; x < width; ++x) {
                out.data[x * height + (height - 1 - y)] = data[y * width + x];
            }
        }
        return out;
    }
};

}  // namespace aoc

template <>
struct std::hash<aoc::Vec2> {
    size_t operator()(aoc::Vec2 v) const noexcept {
        uint64_t h1 = static_cast<uint64_t>(v.x) * 0x9e3779b97f4a7c15ULL;
        uint64_t h2 = static_cast<uint64_t>(v.y) * 0xbf58476d1ce4e5b9ULL;
        return static_cast<size_t>(h1 ^ (h2 + 0x9e3779b97f4a7c15ULL + (h1 << 6) + (h1 >> 2)));
    }
};
