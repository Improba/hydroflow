const first = (time: string) => `First recorded at ${time} s of simulated time.`

/** Codes of crates/hydroflow-app/src/phrases.rs. Null shows the sentence of the server as it is.
 * A text here replaces it where `plain` shows it. */
export const server = {
  refused: null,
  draft_changed_on_disk: null, draft_unknown: null, cells_not_square: null,
  opening_off_ground: null, opening_no_width: () => 'Both ends are at the same place. Show two different ends.',
  openings_overlap: null, place_outside: null, places_same_name: null, places_too_many: null,
  level_below_ground: null, slope_needs_roughness: null, threshold_too_small: null,
  label: () => 'Enter a short text, 160 characters at most.',
  positive_number: () => 'Enter a number above zero.',
  terrain_missing_cells: () => 'This ground has gaps. Choose a file with heights everywhere.',
  terrain_date: () => 'Enter the date as 2026, 2026-03 or 2026-03-13.',
  terrain_vertical_missing: () => 'Studio reads heights in metres measured from NGF-IGN69 only.',
  terrain_vertical: () => 'Studio reads heights in metres measured from NGF-IGN69 only.',
  terrain_horizontal: () => 'Studio reads French Lambert-93 files only. This file uses other coordinates, or does not say which.',
  terrain_file: () => 'This file cannot be read. Choose a GeoTIFF with one band of heights, or a ZIP that holds one.',
  river_no_slope: null, river_torrent: null, staggered: null, maximum_too_high: null,
  no_friction: null, no_scheme: null, no_maximum_maps: null,
  outflow_approximate: (time: string) => `Free outflow used an approximate boundary condition, so the result may depend on the initial water. ${first(time)}`,
  outflow_backflow: (time: string) => `Water entered through a free outlet. ${first(time)}`,
  level_loose: null, inlet_torrential: null,
  faces_meet: null, faces_meet_trial: null, time_limit: null, stop_requested: null,
  side: null, side_width: null, side_part: null, side_parts: null,
}
