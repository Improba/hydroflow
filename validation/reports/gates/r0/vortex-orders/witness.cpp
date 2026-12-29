// Fixed L10 arithmetic witness. Use the dry-front certificate's rounding checker.
#include "dyadic.hpp"
#include <algorithm>
#include <array>
#include <iostream>
#include <vector>

using namespace audit;
using std::max;
using std::min;
using Cell = std::array<F, 3>;
using Grid = std::vector<Cell>;

F input() {
    Word bits;
    require(bool(std::cin >> bits));
    double x = std::bit_cast<double>(bits);
    require(std::isfinite(x));
    return x;
}

struct Edge {
    int a, b, normal;  // a=-1 or b=-1 denotes a mirror
    F dz, db;
    Cell left{}, right{};
};

F limit(F a, F b) {
    if (a.v == 0 || b.v == 0 || (a.v < 0) != (b.v < 0)) return 0;
    return abs(a) < abs(b) ? a : b;
}

std::vector<Edge> terrain(int n, const std::vector<F>& z) {
    std::vector<Edge> edges;
    for (int k : {1,2}) {
        for (int line=0; line<n; ++line) {
            auto index = [&](int i) { return k == 1 ? line*n + i : i*n + line; };
            std::vector<F> d(n+1), p(n);
            for (int i=1; i<n; ++i) d[i] = z[index(i)] - z[index(i-1)];
            d[0] = d[1];
            d[n] = d[n-1];
            for (int i=0; i<n; ++i) p[i] = limit(d[i],d[i+1]);
            edges.push_back({-1,index(0),k,0,0});
            for (int i=1; i<n; ++i)
                edges.push_back({index(i-1),index(i),k,d[i],d[i]-(p[i-1]+p[i])/2});
            edges.push_back({index(n-1),-1,k,0,0});
        }
    }
    return edges;
}

void flux(Edge& e, const Grid& state, F g) {
    int k = e.normal, t = 3-k;
    Cell a = state[e.a < 0 ? e.b : e.a], b = state[e.b < 0 ? e.a : e.b];
    if (e.a < 0) a[k] = -a[k];
    if (e.b < 0) b[k] = -b[k];
    F dz = e.dz, db = e.db;
    F delta = b[0] - a[0] + dz;
    F l = max(F(0), min(dz-db, delta));
    F r = max(F(0), min(db-dz, -delta));
    F m = max(l, dz+r);
    F h = max(F(0), a[0]-(m-l)), j = max(F(0), b[0]-(m-dz-r));
    require(h.v > 0 && j.v > 0 && h.v <= a[0].v && j.v <= b[0].v);
    F u = a[k]/a[0], v = b[k]/b[0];
    F c = sqrt(g*h), d = sqrt(g*j);
    F p = max({F(0), u+c, v+d}), q = max({F(0), c-u, d-v});
    F denominator = p+q, product = q*p;
    require(denominator.v > 0);
    auto hll = [&](F x, F y, F left, F right) {
        return (p*left + q*right - product*(y-x))/denominator;
    };
    F f = h*u, w = j*v;
    F mass = hll(h,j,f,w);
    F normal = hll(f,w, f*u + g*h*h/2, w*v + g*j*j/2);
    F tangent = mass * (mass.v >= 0 ? a[t]/a[0] : b[t]/b[0]);
    if (e.a < 0 || e.b < 0) require(mass.v == 0 && tangent.v == 0);
    F dl = max(F(0),min(db,m-a[0])), dr = max(F(0),min(-db,m-dz-b[0]));
    e.left[0] = e.right[0] = mass;
    e.left[t] = e.right[t] = tangent;
    e.left[k] = normal + g/2*(a[0]+h)*(m-dl);
    e.right[k] = normal + g/2*(b[0]+j)*(m-dz-dr);
}

void witness(int n, const std::vector<F>& z, Grid state, F g, F cutoff, F cfl) {
    checked = 0;
    auto edges = terrain(n,z);
    int steps = 0;
    F time, dx = F(20)/n, least(1);
    struct Faces { Cell west,east,south,north; };
    std::vector<Faces> faces(n*n);
    while (time < 1) {
        F ax, ay;
        for (const Cell& a : state) {
            require(cutoff < a[0]);
            F c = sqrt(g*a[0]);
            ax = max(ax, abs(a[1]/a[0])+c);
            ay = max(ay, abs(a[2]/a[0])+c);
        }
        F remaining = 1-time;
        F dt = min(cfl/(ax/dx + ay/dx), remaining);
        F w = dt/dx;
        F next = time + dt;
        require(time < next && next.v <= 1 && ++steps < n);
        require((next.v == 1) == (dt.v == remaining.v));
        for (auto& e : edges) {
            flux(e,state,g);
            if (e.a >= 0) (e.normal == 1 ? faces[e.a].east : faces[e.a].north) = e.left;
            if (e.b >= 0) (e.normal == 1 ? faces[e.b].west : faces[e.b].south) = e.right;
        }
        for (int i=0; i<n*n; ++i) {
            auto& [a,b,c,d] = faces[i];
            F out = max(F(0),-a[0]) + max(F(0),b[0]) + max(F(0),-c[0]) + max(F(0),d[0]);
            require((w*out).v <= state[i][0].v);
            for (int k=0; k<3; ++k)
                state[i][k] = state[i][k] - w*(b[k]-a[k]) - w*(d[k]-c[k]);
            require(cutoff < state[i][0]);
            least = min(least,state[i][0]);
        }
        time = next;
    }
    require(time.v == 1);
    std::cout << n << ' ' << steps << ' ' << checked << ' ' << std::bit_cast<Word>(least.v) << '\n';
    for (const Cell& a : state)
        for (F x : a) std::cout << std::bit_cast<Word>(x.v) << '\n';
}

int main() {
    controls();
    F g = input(), cutoff = input(), cfl = input();
    for (int n : {16,32,64}) {
        Grid state(n*n);
        std::vector<F> z(n*n);
        for (int i=0; i<n*n; ++i) {
            z[i] = input();
            state[i] = {1,input(),input()};
        }
        witness(n,z,state,g,cutoff,cfl);
        witness(n,std::vector<F>(n*n),state,g,cutoff,cfl);
    }
}
