// Verify a proposed binary64 result by exact comparisons with its rounding cell.
#pragma once
#include <bit>
#include <cmath>
#include <cstdint>
#include <limits>
#include <stdexcept>

namespace audit {
using Word = std::uint64_t;
using Wide = unsigned __int128;
static_assert(sizeof(double) == sizeof(Word) && std::numeric_limits<double>::is_iec559
              && std::numeric_limits<double>::digits == 53);
constexpr Word implicit = Word(1) << 52;
inline Word checked = 0;

void require(bool ok) {
    if (!ok) throw std::runtime_error("arithmetic certificate failed");
}

// Magnitudes m * 2^e. Original input coefficients use at most 53 bits.
struct D { Wide m; int e; };

D magnitude(double x) {
    Word bits = std::bit_cast<Word>(x);
    int biased = (bits >> 52) & 2047;
    require(biased < 2047);
    Word fraction = bits & (implicit - 1);
    return biased ? D{implicit + fraction, biased - 1075} : D{fraction, -1074};
}

D product(D a, D b) {
    return {a.m*b.m, a.e+b.e};
}

int width(Wide m) {
    Word hi = m >> 64;
    return hi ? 64 + std::bit_width(hi) : std::bit_width(Word(m));
}

int compare(D a, D b) {
    if (!a.m || !b.m) return (a.m != 0) - (b.m != 0);
    int delta = a.e + width(a.m) - b.e - width(b.m);
    if (delta) return delta;
    // Equal leading powers, so the shifted value fits in the wider field.
    if (a.e > b.e) a.m <<= a.e - b.e;
    if (a.e < b.e) b.m <<= b.e - a.e;
    return (a.m > b.m) - (a.m < b.m);
}

enum Op { add, multiply, divide, root };

bool valid(Op op, double x, double y, double result) {
    D a = magnitude(x), b = magnitude(y), r = magnitude(result);
    bool negative = std::signbit(x) != std::signbit(y);
    D exact = a;
    if (op == add) {
        if (std::abs(x) < std::abs(y)) return valid(add, y, x, result);
        int shift = a.e - b.e;
        if (shift > 55) return result == x;
        Wide top = a.m << shift;
        exact = {negative ? top - b.m : top + b.m, b.e};
        negative = std::signbit(x);
    }
    if (op == multiply) exact = product(a, b);
    if (op == divide) require(b.m != 0);
    if (op == root) {
        require(x >= 0);
        negative = false;
    }
    if (r.m && std::signbit(result) != negative) return false;
    // Compare |exact output| to t by moving division or root to the other side.
    auto side = [&](D t) {
        if (op == divide) t = product(b, t);
        if (op == root) t = product(t, t);
        return compare(exact, t);
    };
    bool even = (r.m & 1) == 0;
    int upper = side({2*r.m + 1, r.e - 1});
    if (upper > 0 || (!even && upper == 0)) return false;
    if (!r.m) return true;
    bool half_spacing = r.m == implicit && r.e > -1074;
    D lower = half_spacing ? D{4*r.m - 1, r.e - 2} : D{2*r.m - 1, r.e - 1};
    int bottom = side(lower);
    return bottom > 0 || (even && bottom == 0);
}

double verify(Op op, double a, double b, double result) {
    require(valid(op, a, b, result));
    ++checked;
    return result;
}

struct F {
    double v;
    F(double x = 0) : v(x) {}
    F operator-() const { return -v; }
    friend F operator+(F a, F b) { return verify(add, a.v, b.v, a.v + b.v); }
    friend F operator-(F a, F b) { return a + (-b); }
    friend F operator*(F a, F b) { return verify(multiply, a.v, b.v, a.v * b.v); }
    friend F operator/(F a, F b) { return verify(divide, a.v, b.v, a.v / b.v); }
    friend F sqrt(F a) { return verify(root, a.v, 0, std::sqrt(a.v)); }
    friend F abs(F a) { return std::abs(a.v); }
    friend bool operator<(F a, F b) { return a.v < b.v; }
};

void controls() {
    double tiny = std::numeric_limits<double>::denorm_min();
    require(valid(add, 1, 0x1p-53, 1) && !valid(add, 1, 0x1p-53, 0x1.0000000000001p0));
    require(valid(add, 1, -0x1p-54, 1) && !valid(add, 1, -0x1p-53, 1));
    require(valid(add, -1, tiny, -1) && !valid(add, -1, tiny, 1));
    require(valid(multiply, tiny, .5, 0) && !valid(multiply, tiny, .5, tiny));
    require(valid(divide, 3*tiny, 2, 2*tiny) && !valid(divide, 3*tiny, 2, tiny));
    require(valid(root, tiny, 0, 0x1p-537) && !valid(root, 2, 0, 0x1.6a09e667f3bccp0));
    const double samples[] = {0, tiny, 0x0.fffffffffffffp-1022, 0x1p-1022,
                              0x1p-56, 0x1p-55, 0x1.fffffffffffffp-1, 1, 3,
                              0x1p512, std::numeric_limits<double>::max()};
    auto challenge = [](Op op, double x, double y, double z) {
        if (!std::isfinite(z)) return;
        require(valid(op, x, y, z));
        for (double direction : {-INFINITY, INFINITY}) {
            double bad = std::nextafter(z, direction);
            if (std::isfinite(bad)) require(!valid(op, x, y, bad));
        }
    };
    for (double x : samples) {
        challenge(root, x, 0, std::sqrt(x));
        for (double y : samples) {
            challenge(add, x, y, x+y);
            challenge(add, -x, y, y-x);
            challenge(multiply, -x, y, -x*y);
            if (y != 0) challenge(divide, x, y, x/y);
        }
    }
}
} // namespace audit
