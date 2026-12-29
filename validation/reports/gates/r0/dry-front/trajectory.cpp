// Arithmetic witness for a closed, flat, symmetric dam-break strip.
#include "dyadic.hpp"
#include <algorithm>
#include <iostream>
#include <vector>

using namespace audit;
using std::max;
using std::min;

struct State { F h, q; };
struct Trace { F h, u, c, f, pressure_flux; };

Trace trace(State s, F g, F cutoff) {
    F u = cutoff < s.h ? s.q / s.h : 0;
    F f = s.h * u;
    return {s.h, u, sqrt(g * s.h), f, f*u + g*s.h*s.h/2};
}

State flux(Trace a, Trace b) {
    F p = max({F(0), a.u+a.c, b.u+b.c});
    F m = max({F(0), a.c-a.u, b.c-b.u});
    F denominator = p+m;
    if (denominator.v == 0) {
        require(a.h.v == 0 && b.h.v == 0);
        return {};
    }
    F product = m*p;
    auto hll = [&](F x, F y, F left, F right) {
        return (p*left + m*right - product*(y-x))/denominator;
    };
    return {hll(a.h, b.h, a.f, b.f), hll(a.f, b.f, a.pressure_flux, b.pressure_flux)};
}

void certify(int n, F depth, F g, F cutoff, F cfl) {
    checked = 0;
    F time, dx = F(10)/n, closest = depth;
    int steps = 0, erased = 0, activated = 0;
    std::vector<State> s(n), faces(n+1);
    std::vector<Trace> t(n+2);
    std::fill_n(s.begin(), n/2, State{depth, 0});
    while (time < 6) {
        F ax, ay;
        for (int i=0; i<n; ++i) {
            Trace z = t[i+1] = trace(s[i], g, cutoff);
            ax = max(ax, abs(z.u)+z.c);
            ay = max(ay, z.c);
        }
        t.front() = trace({s.front().h, -s.front().q}, g, cutoff);
        t.back() = trace({s.back().h, -s.back().q}, g, cutoff);
        F remaining = 6-time;
        F dt = min(cfl/(ax/dx + ay/dx), remaining);
        F w = dt/dx;
        F next = time + dt;
        require(time < next && next.v <= 6 && ++steps < n);
        require((next.v == 6) == (dt.v == remaining.v));
        for (int i=0; i<=n; ++i) faces[i] = flux(t[i], t[i+1]);
        require(faces.front().h.v == 0 && faces.back().h.v == 0);
        for (int i=0; i<n; ++i) {
            State a = faces[i], b = faces[i+1];
            F out = max(F(0), -a.h) + max(F(0), b.h);
            require((w*out).v <= s[i].h.v && (s[i].h.v || !out.v));
            F h = s[i].h - w*(b.h-a.h);
            F q = s[i].q - w*(b.q-a.q);
            require(h.v >= 0);
            closest = min(closest, abs(h-cutoff));
            if (cutoff < h) {
                if (!(cutoff < s[i].h)) ++activated;
            } else {
                if (q.v != 0) ++erased;
                q = 0;
            }
            s[i] = {h, q};
        }
        time = next;
    }
    require(time.v == 6 && erased && activated && closest.v > 0);
    std::cout << n << ' ' << steps << ' ' << checked << ' ' << activated << ' '
              << erased << ' ' << std::hexfloat << closest.v << '\n';
    for (auto z : s) std::cout << z.h.v << '\n';
}

int main() {
    controls();
    F depth(.005), g(9.81), cutoff(1e-6), cfl(.9);
    std::cout << std::hexfloat << depth.v << ' ' << g.v << ' ' << cutoff.v << ' ' << cfl.v << '\n';
    for (int n : {200,400,800,1600,3200}) certify(n,depth,g,cutoff,cfl);
}
