#include "aoc/aoc.hpp"

#include <cassert>
#include <iostream>
#include <utility>
#include <vector>

int main() {
    // Grid & Vec2
    auto grid = aoc::Grid<char>::from_chars("S..\n.#E\n");
    assert(grid.width == 3 && grid.height == 2);
    assert(grid.find('S') == (aoc::Vec2{0, 0}));
    assert(grid.find('E') == (aoc::Vec2{2, 1}));
    assert(grid.neighbors4({0, 0}).size() == 2);
    assert(grid.rotate_cw().at({1, 0}) == 'S');

    // Graph: BFS & Dijkstra & DisjointSet
    auto bfs = aoc::bfs_shortest_path(
        aoc::Vec2{0, 0},
        [&](aoc::Vec2 p) {
            std::vector<aoc::Vec2> next;
            for (auto n : grid.neighbors4(p)) {
                if (grid.at(n) != '#') next.push_back(n);
            }
            return next;
        },
        [](aoc::Vec2 p) { return p == (aoc::Vec2{2, 1}); });
    assert(bfs.has_value() && bfs->first == 3);

    auto dij = aoc::dijkstra<int64_t>(
        0,
        [](int n) -> std::vector<std::pair<int, int64_t>> {
            if (n == 0) return {{1, 10}, {2, 2}};
            if (n == 2) return {{1, 3}};
            return {};
        },
        [](int n) { return n == 1; });
    assert(dij.has_value() && dij->first == 5);

    aoc::DisjointSet dsu(4);
    assert(dsu.unite(0, 1));
    assert(dsu.unite(1, 2));
    assert(!dsu.unite(0, 2));
    assert(dsu.components() == 2);

    // Math
    assert(aoc::gcd(24, -36) == 12);
    assert(aoc::lcm(12, 18) == 36);
    assert(aoc::mod_inv(3, 11) == 4);
    assert(aoc::mod_pow(2, 10, 1000) == 24);
    std::vector<std::pair<int64_t, int64_t>> congs{{2, 3}, {3, 5}, {2, 7}};
    assert(aoc::crt(congs) == (std::pair<int64_t, int64_t>{23, 105}));

    std::vector<aoc::Vec2> sq{{0, 0}, {3, 0}, {3, 3}, {0, 3}};
    int64_t area2 = aoc::shoelace_area2(sq);
    assert(area2 == 18 && aoc::interior_lattice_points(area2, 12) == 4);

    // Parsing
    auto ints = aoc::extract_ints<int64_t>("x=-5, y=12..18, 2-4");
    assert((ints == std::vector<int64_t>{-5, 12, 18, 2, 4}));
    auto blks = aoc::blocks("a\nb\n\nc\n");
    assert(blks.size() == 2 && blks[0] == "a\nb" && blks[1] == "c");

    std::cout << "cpp_utils_test passed\n";
    return 0;
}
