import { figure } from '../index.ts'

const first = (time: string) => `First recorded at ${figure(time)} s of simulated time.`
const time = (seconds = '') => Number(seconds) % 36 ? `${figure(seconds)} s` : `${figure(String(Number(seconds) / 3600))} h`

/** Codes of crates/hydroflow-app/src/phrases.rs. Null shows the sentence of the server as it is.
 * A text here replaces it where `plain` shows it. */
export const server = {
  refused: null,
  draft_changed_on_disk: null, draft_unknown: null, cells_not_square: null,
  opening_off_ground: null, opening_no_width: () => 'Both ends are at the same place. Show two different ends.',
  openings_overlap: null, place_outside: null, places_same_name: null, places_too_many: null,
  whole_seconds: () => 'Enter a time above zero, in whole seconds.',
  terrain_too_large: null, terrain_too_long: null,
  level_below_ground: null, slope_needs_roughness: null, threshold_too_small: null,
  curve_late_start: null, curve_not_later: null, curve_negative: null, curve_too_many: null, level_too_low: null,
  curve_too_short: (end: string, study: string) => `These values stop after ${time(end)} and the study lasts ${time(study)}. Give the rest of the values, or a shorter duration.`,
  label: () => 'Enter a short text, 160 characters at most.',
  positive_number: () => 'Enter a number above zero.',
  terrain_missing_cells: (cells: string) => `This ground has ${figure(cells)} cells without a height. Keep a part without gaps.`,
  terrain_date: () => 'Enter the date as 2026, 2026-03 or 2026-03-13.',
  terrain_vertical_missing: () => 'Studio reads heights in metres measured from NGF-IGN69 only.',
  terrain_vertical: () => 'Studio reads heights in metres measured from NGF-IGN69 only.',
  terrain_horizontal: () => 'Studio reads French Lambert-93 files only. This file uses other coordinates, or does not say which.',
  terrain_file: () => 'This file cannot be read. Choose a GeoTIFF with one band of heights, or a ZIP that holds one.',
  terrain_compression: (name: string) => `Studio cannot read this file: its compression is ${name}. Save it again without compression, or with LZW, for example in QGIS.`,
  zone_outside: (from: string, to: string, low: string, high: string) => `This part goes from ${figure(from)} to ${figure(to)} m, but the ground goes from ${figure(low)} to ${figure(high)} m. Correct its limits.`,
  zone_empty: () => 'The west limit must be below the east one, and the south limit below the north one.',
  zone_too_small: () => 'This part is smaller than one cell. Choose a larger part, or smaller cells first.',
  highest_at_end: null, highest_mean_at_end: null, estimate_unknown: null,
  river_no_slope: null, river_torrent: null, staggered: null, maximum_too_high: null,
  no_friction: null, no_scheme: null, no_maximum_maps: null,
  outflow_approximate: (time: string) => `Free outflow used an approximate boundary condition, so the result may depend on the initial water. ${first(time)}`,
  outflow_backflow: (time: string) => `Water entered through a free outlet. ${first(time)}`,
  level_loose: null, inlet_torrential: null,
  faces_meet: null, faces_meet_trial: null, time_limit: null, stop_requested: null,
  side: null, side_width: null, side_part: null, side_parts: null,
}
