#pragma once

#include <algorithm>
#include <cstddef>
#include <functional>
#include <optional>
#include <queue>
#include <unordered_map>
#include <utility>
#include <vector>

namespace aoc {

template <typename Node, typename NeighborsFn>
std::unordered_map<Node, size_t> bfs_distances(const Node& start, NeighborsFn&& neighbors) {
    std::unordered_map<Node, size_t> dist;
    std::queue<Node> q;
    dist.emplace(start, 0);
    q.push(start);

    while (!q.empty()) {
        Node cur = std::move(q.front());
        q.pop();
        size_t d = dist.at(cur);
        for (const auto& next : neighbors(cur)) {
            if (!dist.contains(next)) {
                dist.emplace(next, d + 1);
                q.push(next);
            }
        }
    }
    return dist;
}

template <typename Node, typename NeighborsFn, typename GoalFn>
std::optional<std::pair<size_t, std::vector<Node>>> bfs_shortest_path(
    const Node& start, NeighborsFn&& neighbors, GoalFn&& is_goal) {
    std::unordered_map<Node, std::optional<Node>> parent;
    std::queue<Node> q;
    parent.emplace(start, std::nullopt);
    q.push(start);

    while (!q.empty()) {
        Node cur = std::move(q.front());
        q.pop();
        if (is_goal(cur)) {
            std::vector<Node> path;
            std::optional<Node> trace = cur;
            while (trace.has_value()) {
                path.push_back(*trace);
                trace = parent.at(*trace);
            }
            std::reverse(path.begin(), path.end());
            return std::make_pair(path.size() - 1, std::move(path));
        }
        for (const auto& next : neighbors(cur)) {
            if (!parent.contains(next)) {
                parent.emplace(next, cur);
                q.push(next);
            }
        }
    }
    return std::nullopt;
}

template <typename Cost, typename Node, typename NeighborsFn, typename GoalFn>
std::optional<std::pair<Cost, std::vector<Node>>> dijkstra(
    const Node& start, NeighborsFn&& neighbors, GoalFn&& is_goal) {
    struct Entry {
        Cost cost;
        Node node;
        bool operator>(const Entry& other) const { return cost > other.cost; }
    };

    std::unordered_map<Node, Cost> dist;
    std::unordered_map<Node, Node> parent;
    std::priority_queue<Entry, std::vector<Entry>, std::greater<Entry>> pq;

    dist.emplace(start, Cost{});
    pq.push(Entry{Cost{}, start});

    while (!pq.empty()) {
        auto [cost, node] = pq.top();
        pq.pop();
        if (auto it = dist.find(node); it != dist.end() && cost > it->second) {
            continue;
        }
        if (is_goal(node)) {
            std::vector<Node> path;
            Node cur = node;
            while (true) {
                path.push_back(cur);
                auto pit = parent.find(cur);
                if (pit == parent.end()) break;
                cur = pit->second;
            }
            std::reverse(path.begin(), path.end());
            return std::make_pair(cost, std::move(path));
        }
        for (const auto& [next, w] : neighbors(node)) {
            Cost nc = cost + w;
            auto it = dist.find(next);
            if (it == dist.end() || nc < it->second) {
                dist[next] = nc;
                parent.insert_or_assign(next, node);
                pq.push(Entry{nc, next});
            }
        }
    }
    return std::nullopt;
}

class DisjointSet {
public:
    explicit DisjointSet(size_t n) : parent_(n), size_(n, 1), components_(n) {
        for (size_t i = 0; i < n; ++i) parent_[i] = i;
    }

    size_t find(size_t x) {
        while (parent_[x] != x) {
            parent_[x] = parent_[parent_[x]];
            x = parent_[x];
        }
        return x;
    }

    bool unite(size_t a, size_t b) {
        size_t ra = find(a);
        size_t rb = find(b);
        if (ra == rb) return false;
        if (size_[ra] < size_[rb]) std::swap(ra, rb);
        parent_[rb] = ra;
        size_[ra] += size_[rb];
        --components_;
        return true;
    }

    size_t size(size_t x) { return size_[find(x)]; }
    [[nodiscard]] size_t components() const noexcept { return components_; }

private:
    std::vector<size_t> parent_;
    std::vector<size_t> size_;
    size_t components_;
};

}  // namespace aoc
