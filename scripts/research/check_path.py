"""Independent monomial and midpoint replay of the Q12-L wall returns."""

import numpy as np


DX = 1 / 16
DT = 1 / 32
STEPS_PER_SAVE = 4
SAVE_DT = STEPS_PER_SAVE * DT
RETURN_WINDOWS = {"D": (48, 164.875, 282.625), "U": (20, 259, 376.75)}


def _column(k, degree):
    powers = np.arange(1, degree + 1, 2)
    sums = powers[:, None] + powers
    kinetic = powers[:, None] * powers / (sums - 1)
    vertical = 1 / (sums + 1)
    difference = 2 * np.sin(k * DX / 2) / DX
    matrix = kinetic + difference[:, None, None] ** 2 * vertical

    # Evaluation at the surface is the sum of the monomial coefficients.
    response = np.linalg.solve(matrix, np.ones((len(powers), 1)))[..., 0]
    speed = np.sqrt(response.sum(axis=1))
    bed_factor = 1 - difference**2 * (response @ (1 / (powers + 1)))
    return difference * speed, speed, bed_factor


def _matched_quintic(k, frequency):
    # The frequency increases on the positive spatial branch. Enrichment
    # increases it at fixed k, so each cubic k brackets the quintic root.
    lower = np.zeros_like(k)
    upper = k.copy()
    for _ in range(56):
        middle = (lower + upper) / 2
        below = _column(middle, 5)[0] < frequency
        lower = np.where(below, middle, lower)
        upper = np.where(below, upper, middle)
    return (lower + upper) / 2


def _midpoint(frequency, save_steps):
    # Apply the midpoint equation to z' = -i frequency z, starting at z=1.
    half_step = 0.5j * DT * frequency
    advance = (1 - half_step) / (1 + half_step)
    history = np.ones((save_steps[-1] + 1, len(frequency)), dtype=complex)
    history[1:] = advance
    np.cumprod(history, axis=0, out=history)
    return history[save_steps], -np.angle(advance) / DT


def independent(probe, length):
    """Return the matched dispersion and real wall traces for a signed path length."""
    x, start, end = RETURN_WINDOWS[probe]
    start_save = round(start / SAVE_DT)
    end_save = round(end / SAVE_DT)
    save_steps = STEPS_PER_SAVE * np.arange(start_save, end_save + 1)
    wavenumber_spacing = 2 * np.pi / 128
    k = wavenumber_spacing * np.arange(43, 56)
    frequency, face_speed, bed_factor = _column(k, 3)
    delta_k = _matched_quintic(k, frequency) - k
    phase, omega = _midpoint(frequency, save_steps)

    half_angle = k * DX / 2
    face_average = np.cos(half_angle)
    airy_speed = np.sqrt(k * np.tanh(k)) / k
    cell_speed = face_speed * face_average
    weights = np.exp(-0.5 * ((k - 49 * wavenumber_spacing) / 0.22) ** 2)
    elevation = (0.001 / weights.sum()) * weights * np.sinc(half_angle / np.pi)
    face_discharge = elevation * airy_speed / face_average
    forward = (elevation + face_discharge / face_speed) / 2 * phase
    backward = (elevation - face_discharge / face_speed) / 2 * phase.conj()

    direct = np.exp(1j * k * (x - 10))
    image = np.exp(1j * k * (-x - 10))
    # The wall image reverses the sign of discharge. Its forward launch
    # branch is therefore the main left-going term in the return window.
    right = forward * direct + backward * image
    left = backward * direct + forward * image * np.exp(1j * delta_k * length)
    total_elevation = right + left
    total_discharge = (right - left) * cell_speed

    return {
        "time": save_steps * DT,
        "delta_k": delta_k,
        "omega": omega,
        "left": ((total_elevation - total_discharge / airy_speed) @ face_average / 2).real,
        "p": (total_elevation @ (bed_factor * face_average)).real,
    }
