#pragma once

#include <charconv>
#include <cctype>
#include <string_view>
#include <type_traits>
#include <vector>

namespace aoc {

[[nodiscard]] inline std::string_view trim(std::string_view sv) noexcept {
    while (!sv.empty() && std::isspace(static_cast<unsigned char>(sv.front()))) sv.remove_prefix(1);
    while (!sv.empty() && std::isspace(static_cast<unsigned char>(sv.back()))) sv.remove_suffix(1);
    return sv;
}

[[nodiscard]] inline std::vector<std::string_view> split(std::string_view sv,
                                                         std::string_view delim) {
    std::vector<std::string_view> out;
    if (delim.empty()) {
        out.push_back(sv);
        return out;
    }
    size_t pos = 0;
    while (true) {
        size_t next = sv.find(delim, pos);
        if (next == std::string_view::npos) {
            out.push_back(sv.substr(pos));
            break;
        }
        out.push_back(sv.substr(pos, next - pos));
        pos = next + delim.size();
    }
    return out;
}

[[nodiscard]] inline std::vector<std::string_view> lines(std::string_view sv) {
    while (!sv.empty() && (sv.back() == '\n' || sv.back() == '\r')) sv.remove_suffix(1);
    std::vector<std::string_view> out;
    if (sv.empty()) return out;
    size_t pos = 0;
    while (pos <= sv.size()) {
        size_t nl = sv.find('\n', pos);
        if (nl == std::string_view::npos) {
            auto line = sv.substr(pos);
            if (!line.empty() && line.back() == '\r') line.remove_suffix(1);
            out.push_back(line);
            break;
        }
        auto line = sv.substr(pos, nl - pos);
        if (!line.empty() && line.back() == '\r') line.remove_suffix(1);
        out.push_back(line);
        pos = nl + 1;
    }
    return out;
}

[[nodiscard]] inline std::vector<std::string_view> blocks(std::string_view sv) {
    while (!sv.empty() && (sv.back() == '\n' || sv.back() == '\r')) sv.remove_suffix(1);
    while (!sv.empty() && (sv.front() == '\n' || sv.front() == '\r')) sv.remove_prefix(1);
    if (sv.empty()) return {};
    std::string_view sep = sv.find("\r\n\r\n") != std::string_view::npos ? "\r\n\r\n" : "\n\n";
    auto parts = split(sv, sep);
    std::vector<std::string_view> out;
    for (auto p : parts) {
        if (!p.empty()) out.push_back(p);
    }
    return out;
}

template <typename T = int64_t>
[[nodiscard]] std::vector<T> extract_ints(std::string_view sv) {
    static_assert(std::is_integral_v<T>, "extract_ints requires an integral type");
    std::vector<T> out;
    size_t i = 0;
    auto is_digit = [](char c) { return c >= '0' && c <= '9'; };

    while (i < sv.size()) {
        bool neg = std::is_signed_v<T> && sv[i] == '-' && i + 1 < sv.size() &&
                   is_digit(sv[i + 1]) && (i == 0 || !is_digit(sv[i - 1]));
        if (neg || is_digit(sv[i])) {
            size_t start = i;
            if (neg) ++i;
            while (i < sv.size() && is_digit(sv[i])) ++i;
            T val{};
            auto [ptr, ec] = std::from_chars(sv.data() + start, sv.data() + i, val);
            if (ec == std::errc{} && ptr == sv.data() + i) {
                out.push_back(val);
            }
        } else {
            ++i;
        }
    }
    return out;
}

}  // namespace aoc
