/* Exercise the L07 reductions on synthetic updates of the registered draws. */
#include <float.h>
#include <inttypes.h>
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

_Static_assert(FLT_RADIX == 2 && DBL_MANT_DIG == 53 && DBL_MAX_EXP == 1024
               && sizeof(double) == 8, "binary64 required");

enum { WIDTH = 48, SIZE = WIDTH * WIDTH, STEPS = 2000, DRAWS = 200 };
enum { DEPTH, QX, QY, COMPONENTS };
enum fault {
    NOMINAL, OUTWARD_OVERRUN, NAN_MOMENTUM, INF_MOMENTUM, BOTH_NONFINITE,
    LEAK, BELOW_CAP, ABOVE_CAP, MISSING, DUPLICATE, SHORT_FRAME
};

struct metrics {
    int frames;
    int64_t nonfinite;
    double initial_volume;
    double negative_depth;
    double drift;
    int first_nonfinite_step;
    int first_nonfinite_cell;
    int first_nonfinite_component;
    int negative_step;
    int negative_cell;
    int drift_step;
    const char *invalid;
};

static void observe(struct metrics *m, int step, double state[][COMPONENTS], int size)
{
    if (m->invalid)
        return;
    if (step != m->frames || step > STEPS || size != SIZE) {
        m->invalid = "invalid frame index or shape";
        return;
    }
    ++m->frames;
    double sum = 0;
    for (int i = 0; i < size; ++i) {
        for (int c = 0; c < COMPONENTS; ++c) {
            if (!isfinite(state[i][c])) {
                if (!m->nonfinite) {
                    m->first_nonfinite_step = step;
                    m->first_nonfinite_cell = i;
                    m->first_nonfinite_component = c;
                }
                ++m->nonfinite;
            }
        }
        double h = state[i][DEPTH];
        if (isfinite(h)) {
            if (-h > m->negative_depth) {
                m->negative_depth = -h;
                m->negative_step = step;
                m->negative_cell = i;
            }
            sum += h;
        }
    }
    if (m->nonfinite)
        return;
    double volume = sum * 0.0625;
    if (!isfinite(volume) || (!step && volume <= 0)) {
        m->invalid = "invalid volume or initial normalizer";
        return;
    }
    if (!step)
        m->initial_volume = volume;
    double drift = fabs(volume - m->initial_volume) / m->initial_volume;
    if (!isfinite(drift)) {
        m->invalid = "nonfinite relative volume drift";
        return;
    }
    if (drift > m->drift) {
        m->drift = drift;
        m->drift_step = step;
    }
}

static struct metrics run(double initial[][COMPONENTS], enum fault fault, double cap)
{
    double state[SIZE][COMPONENTS];
    for (int i = 0; i < SIZE; ++i)
        for (int c = 0; c < COMPONENTS; ++c)
            state[i][c] = initial[i][c];

    struct metrics m = { .negative_step = -1, .negative_cell = -1, .drift_step = 0,
                         .first_nonfinite_step = -1, .first_nonfinite_cell = -1,
                         .first_nonfinite_component = -1 };
    for (int step = 0; step <= STEPS; ++step) {
        if (step) {
            // Shared faces transfer depth between adjacent cells on each axis.
            double dh = step % 2 ? 0.000317 : -0.000317;
            state[0][DEPTH] += dh;
            state[1][DEPTH] -= dh;
            state[WIDTH + 2][DEPTH] += dh / 3;
            state[2][DEPTH] -= dh / 3;
        }
        if (fault == MISSING && step == STEPS)
            continue;
        int label = (fault == DUPLICATE && step == STEPS / 2) ? step - 1 : step;
        int size = (fault == SHORT_FRAME && step == STEPS / 2) ? SIZE - 1 : SIZE;

        double old_dry = state[0][DEPTH];
        double old_wet = state[1][DEPTH];
        double old_deep = state[2][DEPTH];
        double old_qx = state[1][QX];
        double old_qy = state[2][QY];
        if (step == STEPS / 2) {
            if (fault == OUTWARD_OVERRUN) {
                // Both neighbors use identical flux bits, but the donor overspends.
                double transfer = old_wet + 0x1p-32;
                state[0][DEPTH] += transfer;
                state[1][DEPTH] -= transfer;
            }
            if (fault == LEAK)
                state[2][DEPTH] -= 0x1p-26;
            if (fault == BELOW_CAP || fault == ABOVE_CAP) {
                double factor = fault == BELOW_CAP ? 0.9 : 1.1;
                state[2][DEPTH] -= factor * cap * (m.initial_volume / 0.0625);
            }
            if (fault == NAN_MOMENTUM || fault == BOTH_NONFINITE)
                state[1][QX] = NAN;
        }
        if (step == STEPS && (fault == INF_MOMENTUM || fault == BOTH_NONFINITE))
            state[2][QY] = INFINITY;

        observe(&m, label, state, size);

        // Faults injected into output frames leave subsequent nominal frames intact.
        state[0][DEPTH] = old_dry;
        state[1][DEPTH] = old_wet;
        state[2][DEPTH] = old_deep;
        state[1][QX] = old_qx;
        state[2][QY] = old_qy;
    }
    if (!m.invalid && m.frames != STEPS + 1)
        m.invalid = "incomplete trajectory";
    return m;
}

static void emit_metrics(struct metrics m)
{
    printf("{\"frames\":%d,\"nonfinite_count\":%" PRId64 ",\"negative_depth_m\":%.17g,",
           m.frames, m.nonfinite, m.negative_depth);
    printf("\"max_volume_drift\":");
    if (m.invalid || m.nonfinite)
        printf("null");
    else
        printf("%.17g", m.drift);
    printf(",\"invalid\":");
    if (m.invalid)
        printf("\"%s\"", m.invalid);
    else
        printf("null");
    printf(",\"drift_step\":%d,\"negative_step\":%d,\"negative_cell\":%d,",
           m.drift_step, m.negative_step, m.negative_cell);
    printf("\"first_nonfinite_step\":%d,\"first_nonfinite_cell\":%d,"
           "\"first_nonfinite_component\":%d,\"initial_volume_m3\":%.17g}",
           m.first_nonfinite_step, m.first_nonfinite_cell, m.first_nonfinite_component,
           m.initial_volume);
}

int main(int argc, char **argv)
{
    if (argc != 2)
        return EXIT_FAILURE;
    char *end;
    double cap = strtod(argv[1], &end);
    if (*end || !isfinite(cap) || cap <= 0)
        return EXIT_FAILURE;

    double initial[SIZE][COMPONENTS];
    int max_drift_draw = 0;
    struct metrics worst;
    int64_t frames = 0;
    for (int draw = 0; draw < DRAWS; ++draw) {
        if (fread(initial, sizeof(initial), 1, stdin) != 1)
            return EXIT_FAILURE;
        struct metrics m = run(initial, NOMINAL, cap);
        if (m.invalid || m.nonfinite || m.negative_depth || m.drift > cap)
            return EXIT_FAILURE;
        frames += m.frames;
        if (draw == 0 || m.drift > worst.drift) {
            worst = m;
            max_drift_draw = draw;
        }
    }
    if (getchar() != EOF)
        return EXIT_FAILURE;
    printf("{\"frames\":%" PRId64 ",\"max_drift_draw\":%d,\"worst_nominal_draw\":",
           frames, max_drift_draw);
    emit_metrics(worst);
    printf(",\"controls_draw\":%d,\"controls\":{", DRAWS - 1);
    const char *names[] = { "outward_overrun", "nan_qx", "infinite_qy", "two_nonfinite_values",
                           "wall_leak", "below_volume_cap", "above_volume_cap",
                           "missing_final_step", "duplicate_step", "truncated_frame" };
    for (int fault = OUTWARD_OVERRUN; fault <= SHORT_FRAME; ++fault) {
        printf("%s\"%s\":", fault == OUTWARD_OVERRUN ? "" : ",", names[fault - 1]);
        emit_metrics(run(initial, (enum fault)fault, cap));
    }
    puts("}}");
    return EXIT_SUCCESS;
}
