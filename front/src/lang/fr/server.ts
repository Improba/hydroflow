import type { Say, Texts } from '../index.ts'

const names: Record<string, string> = { north: 'nord', east: 'est', south: 'sud', west: 'ouest' }
const side = (name = '') => `côté ${names[name] ?? name}`
const from = (name = '') => `en partant ${name === 'east' || name === 'west' ? 'de l’' : 'du '}${names[name] ?? name}`

/** Each code must be said here. */
export const server: Record<keyof Texts['server'], Say> = {
  refused: (_answer, why) => `${why} Rien n’a été enregistré.`,
  draft_changed_on_disk: id => `L’étude en préparation ${id} a été modifiée sur le disque : ses réponses ne sont pas sûres. Commencez-en une nouvelle.`,
  draft_unknown: id => `Aucune étude en préparation ne porte l’identifiant ${id}.`,
  cells_not_square: () => 'Ses mailles doivent être carrées.',
  opening_off_ground: () => 'Cet emplacement dépasse le bout du bord, ou il est plus étroit qu’une maille. Montrez-le de nouveau.',
  opening_no_width: () => 'Les deux extrémités sont au même endroit. Montrez deux extrémités différentes.',
  openings_overlap: () => 'La rivière entre là où l’eau sort. Montrez deux endroits séparés.',
  place_outside: () => 'Un lieu est en dehors du terrain. Corrigez-le ou retirez-le.',
  places_same_name: () => 'Deux lieux portent le même nom. Donnez à chacun le sien.',
  places_too_many: () => 'Donnez 30 lieux au plus. Tout autre lieu peut se lire après le calcul.',
  level_below_ground: () => 'Ce niveau d’eau est plus bas que tout le terrain. Corrigez-le, ou choisissez un terrain sec.',
  slope_needs_roughness: () => 'Une rivière donnée par sa pente a besoin d’une rugosité. Saisissez-en une, ou retirez la pente.',
  threshold_too_small: () => 'Saisissez au moins 0,000001 m. En dessous de cette hauteur d’eau, le terrain compte comme sec.',
  label: () => 'Saisissez un texte court, de 160 caractères au plus.',
  positive_number: () => 'Saisissez un nombre supérieur à zéro.',
  terrain_missing_cells: () => 'Ce terrain a des trous. Choisissez un fichier qui donne l’altitude partout.',
  terrain_date: () => 'Saisissez la date sous la forme 2026, 2026-03 ou 2026-03-13.',
  terrain_vertical_missing: () => 'Studio ne lit que les altitudes en mètres dans le système NGF-IGN69.',
  terrain_vertical: () => 'Studio ne lit que les altitudes en mètres dans le système NGF-IGN69.',
  terrain_horizontal: () => 'Studio ne lit que les fichiers en Lambert-93. Celui-ci utilise d’autres coordonnées, ou ne dit pas lesquelles.',
  terrain_file: () => 'Ce fichier est illisible. Choisissez un GeoTIFF qui contient une seule bande d’altitudes, ou un ZIP qui en contient un.',
  river_no_slope: place => `Pente de la rivière non donnée, ${place} : son niveau d’eau peut être trop bas. La partie la plus profonde peut recevoir trop de débit. Donnez la pente en amont.`,
  river_torrent: place => `Régime torrentiel d’après la pente donnée, ${place}. La vitesse d’entrée est limitée à la vitesse critique, moins en eau profonde. Vérifiez la pente.`,
  staggered: () => 'Schéma expérimental : les niveaux d’eau maximaux peuvent être trop hauts là où un front raide se réfléchit ou rencontre une eau lente. Une maille plus fine n’y change rien.',
  maximum_too_high: () => 'Schéma décalé : ce maximum peut être trop haut. Voir S-24 dans les limites.',
  no_friction: () => 'Pas de frottement : numerics.manning est absent, donc rien au fond ne ralentit l’eau. Les hauteurs d’eau, les vitesses et les heures d’arrivée en dépendent.',
  no_scheme: () => 'Aucun schéma choisi : numerics.scheme est absent, donc le schéma d’ordre 1 est utilisé. Les résultats dépendent du schéma.',
  no_maximum_maps: () => 'Pas de cartes des maximums : outputs.hazard est absent. Les cartes des maximums, les heures d’arrivée et les durées ne pourront pas être exportées de ce calcul.',
  outflow_approximate: time => `La sortie libre a utilisé une extrapolation approchée, en régime critique ou fluvial, à partir de t = ${time} s. Le résultat peut dépendre de l’eau présente au départ. Vérifiez-le.`,
  outflow_backflow: time => `De l’eau est rentrée par la sortie libre à partir de t = ${time} s. Vérifiez la condition de sortie et diagnostics.backflow_m3.`,
  level_loose: time => `L’eau est sortie librement au-dessus d’un niveau de rivière imposé à partir de t = ${time} s. Ce niveau n’y a eu aucun effet. Comparez-le au fond.`,
  inlet_torrential: (first, last) => `Hauteur d’eau inférieure à la hauteur critique à une entrée de rivière : la première fois à ${first} s, la dernière à ${last} s, avec des interruptions possibles. Normal quand le départ est à sec. Si cela dure, déplacez l’entrée.`,
  faces_meet: (place, time, entered, left) => `De l’eau est entrée à côté d’eau qui sortait, ${place}, t = ${time} s : ${entered} m³ entrés, ${left} m³ sortis.`,
  faces_meet_trial: () => 'La vitesse le long du côté peut y être fausse. Dans un essai : 14 % d’erreur en un point à dix mailles, 1,5 % en moyenne au-delà, 62 à 100 % plus près, et davantage avec des mailles plus fines.',
  time_limit: () => 'Limite de temps de calcul atteinte. Reprenez le calcul pour continuer depuis son dernier point de reprise.',
  stop_requested: () => 'Arrêt demandé. Reprenez le calcul pour continuer depuis son dernier point de reprise.',
  side,
  side_width: (name, width) => `${side(name)}, sur ${width} m de large`,
  side_part: (name, part, origin) => `${side(name)}, segment ${part} ${from(origin)}`,
  side_parts: (name, first, last, origin) => `${side(name)}, segments ${first} et ${last} ${from(origin)}`,
}
