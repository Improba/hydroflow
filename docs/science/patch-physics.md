# Fixed patch in a linear channel

Technical proposal for U4, pending verification. Use unit width, per density,
constant depth H, gravity g, flat bed, small perturbations, known zero shear,
no current and no transverse motion. All pressures below are perturbations
above the equilibrium field. The unit of P is m²/s².

## One state and one operator

Store elevation η in cells of width dx. At each internal face j store the
cumulative discharge ψ_j(z) from the bed to height z as continuous P1 on
N_j equal intervals. Its bottom value is zero and its top value is Q_j.
Use two intervals outside and four inside a fixed patch, with a coarse face
at each patch endpoint. Use one order everywhere for uniform runs. At a rigid end
set the entire face profile to zero. Write Dψ=(ψ_R−ψ_L)/dx in each cell,
Bψ=DQ, u=ψ′ on faces and w=−Dψ in cells. This gives layer continuity,
w at the bed zero and w at the surface equal to η_t.

Use the union of the two face grids in each cell. Interpolate coarse ψ
linearly to this grid, equivalently repeat the coarse layer velocity. A fine
profile restricts by retaining cumulative values at coarse nodes, equivalently
averaging u by layer thickness. This preserves Q and round-trips any coarse
profile. The lost horizontal kinetic energy for an actual velocity projection
is ∫(u_f−u_c)² dz/2. Test that identity on a nonconstant profile. During
propagation keep the native DOFs fixed. Accumulate forces by the transpose
of the interpolation used for work, without overwriting any fine profile.

With all integrals from −H to 0 and the common dx factored out, assemble

    vᵀ M ψ = Σ_faces ∫ v′ψ′ dz + Σ_cells ∫ (Dv)(Dψ) dz
    η_t = −Bψ                    M ψ_t = g Bᵀη.

M is positive definite by the face term and the bed condition. Use the U3
stiffness and consistent mass matrices. A cell with interpolation matrices
L,R adds [−L,R]ᵀ mass [−L,R]/dx². Given the same sampled η,Q for each
run, initialize interior nodes by minimizing ψᵀMψ at fixed Q, i.e. solve
(Mψ)_interior=0. The evolution preserves this constraint because the
forcing acts only at the top. Thus the nodal cache represents a single
state with two independent fields. Check drift in the interior residual.

At uniform order a Fourier component gives the U3 column matrix with
κ=2 sin(k dx/2)/dx, the staggered symbol replacing the collocated symbol
of the sensitivity trial. Eliminating interior nodes gives ω²=gκ²/R(κ)
and the bed gain B_bed(κ)/R(κ) using the U3 upward reactions. The same
derivation with a cellwise Fourier multiplier would miss the cross terms
between faces of different orders.

## One solve per step

Let a=Δψ/dt and bars denote endpoint averages. Implicit midpoint gives

    (M + g dt² BᵀB/4) a = g Bᵀ(ηⁿ − dt Bψⁿ/2)
    ψⁿ⁺¹ = ψⁿ + dt a             ηⁿ⁺¹ = ηⁿ − dt B(ψⁿ + dt a/2).

The unforced frequency maps to 2 atan(ω dt/2)/dt. Compare this temporal
dispersion separately from vertical error. For the outgoing test wrap the two ends of the full period.
Assemble the seam once and include its corner blocks in the symmetric
solve. For the return case put zero profiles at the two rigid walls.
Both directions evolve
in the same matrix. Compare with and without that wall at the same probes.
Count all cells and the periodic seam in cost and budgets.

## Fluxes, work and independent checks

Use the midpoint pressure from vertical acceleration, with P′=Da=−w_t,

    P_i(z) = g η̄_i − ∫[z,0] Da_i(ξ) dξ
    P_b,i = g η̄_i − ∫ Da_i dz
    F_i = ∫ P_i dz = gH η̄_i − ∫ (z+H) Da_i dz.

This satisfies the surface and bed conditions. Compute both moments by
precomputed linear weights on native face nodes before differencing.
For pressure at an integer saved time use M a*=g Bᵀη at that time, in
place of the midpoint solve. For a few fixed probes, precompute each
probe row via one transpose solve with M and apply it to the surface
forcing at every save. Keep midpoint pressures for work and impulses.

Integrating the cell term ∫Dv P′ by parts in height cancels the top
forcing, giving Σ∫v′a′=Σ∫(Dv′)P. Thus in each face layer a′ equals
the layer mean of (P_left−P_right)/dx, where left and right denote cells.
Use this as a separate pressure-force check. Testing one face with v=z+H
gives ΔQ_j/dt=(F_left−F_right)/dx. Consequently for cell momentum
q_i=(Q_L+Q_R)/2 the common primal face flux of (η,q,q_y) is

    (Q̄_j, (F_left+F_right)/2, 0).

At a wall use (0,F_adjacent,0). Recompute local increments from these
fluxes, including each side of both patch ends. The total volume change
is zero. Total x momentum changes by dt(F_first−F_last) each step, the
net impulse of the walls. Equal equilibrium loads cancel. Opposing
parallel wall forces cancel in y, with q_y identically zero. Retain the
two boundary impulses individually. Other sources vanish in this trial.

For the energy per unit area use the cell and face contributions

    e_i = (g η_i² + ∫w_i²)/2 + (∫u_L² + ∫u_R²)/4
    J_j = ∫ ū_j (P_left+P_right)/2 dz.

Compute J exactly on the union grid, e.g. two-point Gauss per interval.
The rate of surface plus vertical energy is −∫P_i Dū_i by vertical
momentum and continuity. The rate of horizontal energy at face j is
∫ū_j(P_left−P_right)/dx by the layer force. Splitting that rate equally
between adjacent cells yields Δe_i/dt=−DJ_i, with J_wall=0. The global
kinetic gain is dt dx Σ g η̄ Bψ̄, opposite the potential gain. No damping
or repeated projection is present. Record local and cumulative defects,
work through each patch end and energy drift, including on the return.
A conserved energy alone does not establish correct transmission.

## Information, cost and scope

Separately exercise the actual restriction and reconstruction path on
opposite prescribed base shears. Carry the independent signed moment
m=∫(z+H/2)U dz=sH³/12 with the profile record through coarsening,
serialization and re-entry. Rebuild U=12m(z+H/2)/H³ and check opposite
layer averages and unchanged m. Both profiles have Q=0 and the same base
energy s²H³/24. Delete the moment and any equivalent signed input in a
control and require refusal, including when only |s| is supplied. The wave
step itself requires explicit s=0 and refuses nonzero or unknown shear.
This sentinel tests storage and refusal only.

Factor the symmetric block tridiagonal matrix once per fixed layout and
dt with block Cholesky or LDLᵀ. Use packed native sizes and reusable
vectors. With n faces and maximum order p, setup costs O(n p³), storage
and a pair of triangular sweeps O(n p²). With p≤4 these are linear in n.
Report all factorizations, solves, storage and measured end-to-end times
including initialization, probes, work, checks and output on the same
thread, mesh and cadence. If the fine fraction is f, the bulk quadratic
work relative to uniform four is roughly f+(1−f)/4 at order two outside,
before fixed costs and transition effects. This is an operation estimate.
Measure savings against every qualifying uniform option at matched error.
A cheaper qualifying uniform coarse run undermines the case for a patch.

Explicitly disabling vertical inertia and using uniform velocity gives
F=gHη in the linear limit. Order one with inertia is dispersive. For the
separate disabled test retain the original cell h,qx,qy and dispatch the
complete production D1 step, including step selection, boundary treatment,
sources and cutoff. Compare with the standalone D1 update. The staggered
midpoint discretization here cannot establish numerical D1 parity.
