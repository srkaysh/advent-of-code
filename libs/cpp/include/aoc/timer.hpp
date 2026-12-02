#pragma once

#include <chrono>
#include <cstdlib>
#include <filesystem>
#include <format>
#include <fstream>
#include <iostream>
#include <optional>
#include <sstream>
#include <string>
#include <string_view>

namespace aoc {

[[nodiscard]] inline std::string format_duration(std::chrono::nanoseconds ns) {
    auto count = ns.count();
    if (count < 1'000) return std::format("{} ns", count);
    if (count < 1'000'000) return std::format("{:.2f} µs", static_cast<double>(count) / 1e3);
    if (count < 1'000'000'000) return std::format("{:.2f} ms", static_cast<double>(count) / 1e6);
    return std::format("{:.3f} s", static_cast<double>(count) / 1e9);
}

[[nodiscard]] inline std::string read_file(const std::filesystem::path& path) {
    std::ifstream ifs(path, std::ios::binary);
    if (!ifs) {
        std::cerr << "Failed to open input file: " << path << '\n';
        std::exit(1);
    }
    std::ostringstream oss;
    oss << ifs.rdbuf();
    return oss.str();
}

template <typename T>
[[nodiscard]] inline std::string to_answer_string(const T& val) {
    if constexpr (std::is_convertible_v<T, std::string>) {
        return std::string(val);
    } else {
        std::ostringstream oss;
        oss << val;
        return oss.str();
    }
}

template <typename F1, typename F2>
inline int run_day(int argc, char** argv, F1&& part1, F2&& part2,
                   std::optional<std::string> expected_p1 = std::nullopt,
                   std::optional<std::string> expected_p2 = std::nullopt) {
    bool is_test = false;
    bool use_sample = false;
    int only_part = 0;
    std::optional<std::filesystem::path> custom_input;

    for (int i = 1; i < argc; ++i) {
        std::string_view arg(argv[i]);
        if (arg == "--test" || arg == "-t") {
            is_test = true;
            use_sample = true;
        } else if (arg == "--sample" || arg == "-s") {
            use_sample = true;
        } else if ((arg == "--input" || arg == "-i") && i + 1 < argc) {
            custom_input = std::filesystem::path(argv[++i]);
        } else if ((arg == "--part" || arg == "-p") && i + 1 < argc) {
            only_part = std::stoi(argv[++i]);
        } else {
            custom_input = std::filesystem::path(arg);
        }
    }

    const char* filename = use_sample ? "sample.txt" : "input.txt";
    std::filesystem::path input_path;
    if (custom_input.has_value()) {
        input_path = *custom_input;
    } else if (std::filesystem::exists(filename)) {
        input_path = filename;
    } else {
#ifdef AOC_DAY_DIR
        input_path = std::filesystem::path(AOC_DAY_DIR) / filename;
#else
        input_path = filename;
#endif
    }

    std::string input = read_file(input_path);
    int exit_code = 0;

    auto exec_part = [&](int num, auto&& fn, const std::optional<std::string>& expected) {
        auto t0 = std::chrono::steady_clock::now();
        std::string ans = to_answer_string(fn(std::string_view(input)));
        auto dt = std::chrono::duration_cast<std::chrono::nanoseconds>(
            std::chrono::steady_clock::now() - t0);
        std::cout << std::format("Part {}: {} ({})\n", num, ans, format_duration(dt));
        if (is_test && expected.has_value() && !expected->empty() && ans != *expected) {
            std::cerr << std::format("FAIL Part {}: expected '{}', got '{}'\n", num, *expected,
                                     ans);
            exit_code = 1;
        }
    };

    if (only_part == 0 || only_part == 1) exec_part(1, part1, expected_p1);
    if (only_part == 0 || only_part == 2) exec_part(2, part2, expected_p2);
    return exit_code;
}

}  // namespace aoc
