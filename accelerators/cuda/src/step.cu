// Resident binary64 update. Compile with --fmad=false and launch 128 threads per block.
// The host supplies bed differences, perimeter fluxes and CFL step ratios.
namespace {

constexpr unsigned int threads_per_block = 128u;
constexpr unsigned int warp_width = 32u;
constexpr unsigned int no_bad_cell = ~0u;

enum Failure : unsigned int {
    nonfinite_transport = 1,
    outflow_budget = 2,
    negative_depth = 3,
    invalid_friction = 4,
    invalid_speed = 5,
};

__device__ bool finite_value(double value) {
    constexpr double limit = 1.7976931348623157e308;
    return value >= -limit && value <= limit;
}

__device__ bool finite_row(double4 row) {
    return finite_value(row.x) && finite_value(row.y)
        && finite_value(row.z) && finite_value(row.w);
}

__device__ bool positive_zero(double depth) {
    return __double_as_longlong(depth) == 0;
}

__device__ double2 velocity(double4 cell, double depth, double dry) {
    // A positive trace inherits the center velocity even below the cutoff.
    if (depth > 0.0 && cell.x > dry) {
        return {__ddiv_rn(cell.y, cell.x), __ddiv_rn(cell.z, cell.x)};
    }
    return {0.0, 0.0};
}

__device__ double hll(double sl, double sr, double spread, double fl, double fr, double jump) {
    if (spread == 0.0) {
        return 0.0;
    }
    return __ddiv_rn((sr * fl - sl * fr) + ((sl * sr) * jump), spread);
}

// Order cells west to east or south to north. Discharges are already oriented
// normal and tangential to the face. Return mass, normal momentum on each
// side, and tangential momentum.
__device__ double4 interior(
    double4 left, double4 right, double2 step_bed, double g, double dry, bool& bad_face
) {
    const double dz = step_bed.x;
    const double db = step_bed.y;
    const double hl = left.x;
    const double hr = right.x;
    const double half_g = 0.5 * g;

    // An emergent step carries its entire bed correction as pressure.
    if ((hr == 0.0 && dz >= hl) || (hl == 0.0 && -dz >= hr)) {
        return {0.0, (half_g * hl) * hl, (half_g * hr) * hr, 0.0};
    }

    // Xia surface reconstruction in bed differences.
    const double delta = (hr - hl) + dz;
    const double slope = dz - db;
    if (!finite_value(delta) || !finite_value(slope)) {
        bad_face = true;
        return {};
    }
    const double rise_l = fmax(fmin(slope, delta), 0.0);
    const double rise_r = fmax(fmin(-slope, -delta), 0.0);
    const double m = fmax(rise_l, dz + rise_r);
    const double cut_l = m - rise_l;
    const double cut_r = (m - dz) - rise_r;
    if (!finite_value(cut_l) || !finite_value(cut_r)) {
        bad_face = true;
        return {};
    }
    const double l = fmax(hl - cut_l, 0.0);
    const double r = fmax(hr - cut_r, 0.0);
    const double2 vl = velocity(left, l, dry);
    const double2 vr = velocity(right, r, dry);
    const double cl = __dsqrt_rn(g * l);
    const double cr = __dsqrt_rn(g * r);
    const double sl = fmin(fmin(vl.x - cl, vr.x - cr), 0.0);
    const double sr = fmax(fmax(vl.x + cl, vr.x + cr), 0.0);
    const double spread = sr - sl;
    if (!finite_value(vl.x) || !finite_value(vl.y) || !finite_value(vr.x)
        || !finite_value(vr.y) || !finite_value(cl) || !finite_value(cr)
        || (l > 0.0 && cl == 0.0) || (r > 0.0 && cr == 0.0) || !finite_value(spread)) {
        bad_face = true;
        return {};
    }

    // HLLC uses the upwind tangential velocity selected by mass flux.
    const double ql = l * vl.x;
    const double qr = r * vr.x;
    const double mass = hll(sl, sr, spread, ql, qr, r - l);
    const double fl = ql * vl.x + (half_g * l) * l;
    const double fr = qr * vr.x + (half_g * r) * r;
    const double momentum = hll(sl, sr, spread, fl, fr, qr - ql);
    const double tangent = mass * (mass >= 0.0 ? vl.y : vr.y);

    // Each cap uses the opposite center depth, independently of its trace.
    const double dl = m;
    const double dr = m - dz;
    const double cap_l = hr > dry ? fmin(db, dl - hl) : dl - hl;
    const double cap_r = hl > dry ? fmin(-db, dr - hr) : dr - hr;
    const double force_l = (half_g * (hl + l)) * (dl - fmax(cap_l, 0.0));
    const double force_r = (half_g * (hr + r)) * (dr - fmax(cap_r, 0.0));
    return {mass, momentum + force_l, momentum + force_r, tangent};
}

__device__ double4 swap_discharges(double4 cell) {
    return {cell.x, cell.z, cell.y, cell.w};
}

__device__ double4 transport(
    const double4* cells, const double4* bed, const double4* perimeter,
    unsigned int k, unsigned int i, unsigned int j, unsigned int nx, unsigned int ny,
    double4 here, double g, double dry, double cx, double cy, unsigned int& failure
) {
    bool bad_face = false;

    // Both cells recompute their shared face with identical arguments.
    // The low cell stores the bed step. Swap discharge axes on y faces.
    double4 west;
    if (i == 0u) {
        west = perimeter[j];
    } else {
        const double4 step = bed[k - 1u];
        west = interior(cells[k - 1u], here, {step.x, step.y}, g, dry, bad_face);
    }
    double4 east;
    if (i + 1u == nx) {
        east = perimeter[ny + j];
    } else {
        const double4 step = bed[k];
        east = interior(here, cells[k + 1u], {step.x, step.y}, g, dry, bad_face);
    }
    double4 south;
    if (j == 0u) {
        south = perimeter[2u * ny + i];
    } else {
        const double4 step = bed[k - nx];
        south = interior(swap_discharges(cells[k - nx]), swap_discharges(here),
                         {step.z, step.w}, g, dry, bad_face);
    }
    double4 north;
    if (j + 1u == ny) {
        north = perimeter[2u * ny + nx + i];
    } else {
        const double4 step = bed[k];
        north = interior(swap_discharges(here), swap_discharges(cells[k + nx]),
                         {step.z, step.w}, g, dry, bad_face);
    }

    const double ox = fmax(-west.x, 0.0) + fmax(east.x, 0.0);
    const double oy = fmax(-south.x, 0.0) + fmax(north.x, 0.0);
    const double outgoing = (cx * ox) + (cy * oy);
    const bool dry_outflow = here.x == 0.0 && (ox > 0.0 || oy > 0.0);
    const double h = (here.x - cx * (east.x - west.x)) - cy * (north.x - south.x);
    const double qx = (here.y - cx * (east.y - west.z)) - cy * (north.w - south.w);
    const double qy = (here.z - cx * (east.w - west.w)) - cy * (north.y - south.z);

    // Leave rejected predictions visible. Only project a valid update.
    if (bad_face || !finite_row(west) || !finite_row(east) || !finite_row(south)
        || !finite_row(north) || !finite_value(outgoing) || !finite_value(h)
        || !finite_value(qx) || !finite_value(qy)) {
        failure = nonfinite_transport;
    } else if (dry_outflow || outgoing > here.x) {
        failure = outflow_budget;
    } else if (h < 0.0) {
        failure = negative_depth;
    } else if (h <= dry) {
        return {h, 0.0, 0.0, 0.0};
    }
    return {h, qx, qy, 0.0};
}

__device__ double damp_component(double q, double denominator, int scale) {
    int eq;
    const double fraction = frexp(q, &eq);
    return scalbn(__ddiv_rn(fraction, denominator), eq - scale);
}

// Apply the same exponent-scaled implicit Manning solve as the CPU step.
__device__ bool damp(double4& cell, double dt, double gravity, double n) {
    if (!finite_value(n) || n < 0.0) {
        return false;
    }
    if (n == 0.0 || (cell.y == 0.0 && cell.z == 0.0)) {
        return true;
    }
    int et, eg, er, ed, ec, eq;
    const double t = frexp(dt, &et);
    const double g = frexp(gravity, &eg);
    const double r = frexp(n, &er);
    const double d = frexp(cell.x, &ed);
    const double c = frexp(cbrt(cell.x), &ec);
    const double qx = fabs(cell.y);
    const double qy = fabs(cell.z);
    const double major = frexp(fmax(qx, qy), &eq);
    const double minor = scalbn(fmin(qx, qy), -eq);
    const double mantissa = __ddiv_rn(t * g * r * r * hypot(major, minor), d * d * c);
    const int exponent = et + eg + 2 * er + eq - 2 * ed - ec;

    // Keep the square-root argument bounded even if the friction term overflows.
    const int scale = exponent > 0 ? exponent / 2 : 0;
    const double half = scalbn(0.5, -scale);
    const double radicand = half * half + scalbn(mantissa, exponent - 2 * scale);
    const double denominator = half + __dsqrt_rn(radicand);
    if (!finite_value(denominator) || denominator <= 0.0) {
        return false;
    }
    const double factor = scalbn(__ddiv_rn(1.0, denominator), -scale);
    if (!finite_value(factor)) {
        return false;
    }
    constexpr double smallest_normal = 2.2250738585072014e-308;
    if (factor >= smallest_normal) {
        cell.y = cell.y * factor;
        cell.z = cell.z * factor;
    } else {
        // A subnormal factor can still yield representable discharges.
        cell.y = damp_component(cell.y, denominator, scale);
        cell.z = damp_component(cell.z, denominator, scale);
    }
    return finite_value(cell.y) && finite_value(cell.z);
}

__device__ double4 advance_cell(
    const double4* cells, const double4* bed, const double4* perimeter, const double* manning,
    unsigned int k, unsigned int nx, unsigned int ny, double gravity, double dry, double dt,
    double cx, double cy, double& max_x, double& max_y, unsigned int& failure
) {
    const double4 here = cells[k];
    if (!finite_value(cx) || cx <= 0.0 || !finite_value(cy) || cy <= 0.0
        || !finite_value(gravity) || gravity <= 0.0 || !finite_value(dry) || dry < 0.0
        || !finite_value(dt) || dt <= 0.0) {
        failure = nonfinite_transport;
        return {here.x, here.y, here.z, 0.0};
    }
    const unsigned int i = k % nx;
    const unsigned int j = k / nx;

    // With finite bed differences, five +0 depths give zero flux at all faces.
    // As on the CPU, visit -0 depths, positive films and all perimeter cells.
    if (positive_zero(here.x) && here.y == 0.0 && here.z == 0.0
        && i > 0u && i + 1u < nx && j > 0u && j + 1u < ny
        && positive_zero(cells[k - 1u].x) && positive_zero(cells[k + 1u].x)
        && positive_zero(cells[k - nx].x) && positive_zero(cells[k + nx].x)) {
        return {here.x, 0.0, 0.0, 0.0};
    }

    double4 cell = transport(cells, bed, perimeter, k, i, j, nx, ny, here,
                             gravity, dry, cx, cy, failure);
    if (failure != 0u) {
        return cell;
    }
    if (!damp(cell, dt, gravity, manning[k])) {
        failure = invalid_friction;
        return cell;
    }
    const double wave = __dsqrt_rn(gravity * cell.x);
    const bool active = cell.x > dry;
    const double speed_x = active ? fabs(__ddiv_rn(cell.y, cell.x)) + wave : wave;
    const double speed_y = active ? fabs(__ddiv_rn(cell.z, cell.x)) + wave : wave;
    if ((cell.x > 0.0 && wave == 0.0) || !finite_value(speed_x) || !finite_value(speed_y)) {
        failure = invalid_speed;
        return cell;
    }
    max_x = speed_x;
    max_y = speed_y;
    return cell;
}

__device__ void reduce_warp(double& max_x, double& max_y, unsigned int& bad_cell) {
    constexpr unsigned int all_lanes = ~0u;
    for (unsigned int offset = warp_width / 2u; offset > 0u; offset /= 2u) {
        max_x = fmax(max_x, __shfl_down_sync(all_lanes, max_x, offset));
        max_y = fmax(max_y, __shfl_down_sync(all_lanes, max_y, offset));
        const unsigned int other = __shfl_down_sync(all_lanes, bad_cell, offset);
        bad_cell = other < bad_cell ? other : bad_cell;
    }
}

} // namespace

// The host validates grid bounds, bed differences, Manning coefficients and slot indices.
// Store block summaries first, followed by one updated state per observed edge slot.
extern "C" __global__ void advance(
    const double4* cells, const double4* bed, const double4* perimeter, const double* manning,
    const unsigned int* slots, double4* updated, double4* summary, unsigned int nx,
    unsigned int ny, double gravity, double dry, double dt, double cx, double cy,
    unsigned long long* count, double4* packed
) {
    const unsigned int start = blockIdx.x * threads_per_block;
    const unsigned int thread = threadIdx.x;
    const unsigned int k = start + thread;
    double max_x = 0.0;
    double max_y = 0.0;
    unsigned int failure = 0u;
    double4 cell = {0.0, 0.0, 0.0, 0.0};
    if (k < nx * ny) {
        cell = advance_cell(cells, bed, perimeter, manning, k, nx, ny, gravity,
                                          dry, dt, cx, cy, max_x, max_y, failure);
        updated[k] = cell;
        const unsigned int slot = slots[k];
        if (slot != 0u) {
            summary[static_cast<unsigned long long>(gridDim.x) + slot - 1u] = cell;
        }
    }

    // A row can be omitted only if all three bit patterns are positive zero.
    // The full warp participates, including the zero-filled off-grid lanes.
    // One reservation per nonempty warp. At most nx*ny rows are emitted.
    if (packed != nullptr) {
        const unsigned int lane = thread % warp_width;
        const bool emit = (__double_as_longlong(cell.x) | __double_as_longlong(cell.y)
                           | __double_as_longlong(cell.z)) != 0;
        const unsigned int mask = __ballot_sync(0xffffffffu, emit);
        if (mask != 0u) {
            unsigned int base = 0u;
            if (lane == 0u) {
                base = static_cast<unsigned int>(atomicAdd(count, static_cast<unsigned long long>(__popc(mask))));
            }
            base = __shfl_sync(0xffffffffu, base, 0);
            if (emit) {
                const unsigned int before = __popc(mask & ((1u << lane) - 1u));
                packed[base + before] = {cell.x, cell.y, cell.z, static_cast<double>(k)};
            }
        }
    }

    // Off-grid lanes in the final block participate with neutral values.
    constexpr unsigned int warps = threads_per_block / warp_width;
    __shared__ double warp_max_x[warps];
    __shared__ double warp_max_y[warps];
    __shared__ unsigned int warp_bad_cell[warps];
    __shared__ unsigned int flags[threads_per_block];
    unsigned int bad_cell = failure == 0u ? no_bad_cell : k;
    if (failure != 0u) {
        flags[thread] = failure;
    }
    reduce_warp(max_x, max_y, bad_cell);
    const unsigned int warp = thread / warp_width;
    if (thread % warp_width == 0u) {
        warp_max_x[warp] = max_x;
        warp_max_y[warp] = max_y;
        warp_bad_cell[warp] = bad_cell;
    }
    __syncthreads();

    if (warp == 0u) {
        max_x = thread < warps ? warp_max_x[thread] : 0.0;
        max_y = thread < warps ? warp_max_y[thread] : 0.0;
        bad_cell = thread < warps ? warp_bad_cell[thread] : no_bad_cell;
        reduce_warp(max_x, max_y, bad_cell);
        if (thread == 0u) {
            const unsigned int bad_cell_plus_one = bad_cell == no_bad_cell ? 0u : bad_cell + 1u;
            const unsigned int flag = bad_cell == no_bad_cell ? 0u : flags[bad_cell - start];
            summary[blockIdx.x] = {max_x, max_y, static_cast<double>(bad_cell_plus_one),
                                   static_cast<double>(flag)};
        }
    }
}
