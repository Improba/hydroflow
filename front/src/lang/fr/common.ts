import type { Texts } from '../index.ts'

export const common: Texts['common'] = {
  retry: 'Réessayer', refresh: 'Actualiser', close: 'Fermer', closeDialog: 'Fermer la fenêtre', unavailable: 'Non disponible', cancel: 'Annuler',
  models: { dummy: 'Essai synthétique', swe_2d: 'Hydraulique 2D (recherche)' },
  states: { queued: 'En attente', running: 'En cours', completed: 'Terminé', failed: 'Échoué', cancelled: 'Annulé', interrupted: 'Interrompu' },
  quality: {
    pending: 'En attente de résultats', complete: 'Résultats complets', partial: 'Résultats partiels', failed: 'Résultat en échec', unconverged: 'Calcul non convergé',
  },
  fields: {
    depth: 'Hauteur d’eau', velocity_east: 'Vitesse vers l’est', velocity_north: 'Vitesse vers le nord',
    dummy_signal: 'Signal synthétique', dummy_east_component: 'Composante est synthétique', dummy_north_component: 'Composante nord synthétique',
  },
  derived: { extent: 'Zone inondée', speed: 'Vitesse', peak_depth: 'Hauteur d’eau maximale', peak_speed: 'Vitesse maximale' },
  edges: { north: 'Nord', east: 'Est', south: 'Sud', west: 'Ouest' },
  boundaries: {
    wall: 'Mur miroir', outflow: 'Sortie libre', level: 'Niveau d’eau imposé', discharge: 'Débit entrant imposé',
    supercritical_inflow: 'Entrée torrentielle', periodic: 'Périodique', river_inflow: 'Entrée de rivière', river_level: 'Niveau de rivière',
    normal_depth: 'Sortie à hauteur normale', open: 'Ouvert',
  },
  mask: { missing_mask: 'Aucun masque d’exclusion', registration: 'Calage du masque incertain' },
  divided: 'Zones fines : une maille divisée affiche les moyennes de ses mailles fines.',
  mapView: 'Vue de la carte', plan: 'Plan', relief: 'Relief', map: 'Carte', mapQuantity: 'Grandeur affichée', list: ' ; ', openingPlot: 'Ouverture de la courbe…',
  cells: many => `${many} mailles`,
  cell: (column, row) => `Maille ${column}, ${row}`,
  rowColumn: (row, column) => `Ligne ${row}, colonne ${column}`,
  position: (east, north) => `E ${east} m · N ${north} m`,
  at: (value, time) => `${value} à ${time} s`,
  segment: (edge, first, last) => `${edge} · mailles ${first} à ${last}`,
  errors: {
    request: 'La demande locale a échoué. Réessayez.',
    offline: 'Vérifiez que le serveur local HydroFlow fonctionne, puis réessayez.',
    offlineRuns: 'Vérifiez que le serveur local HydroFlow fonctionne, puis réessayez.',
    status: status => `Le serveur local a répondu HTTP ${status}.`,
    statusRuns: status => `Le serveur local a répondu HTTP ${status}. Vérifiez le serveur, puis réessayez.`,
    runList: 'Le serveur local a renvoyé une liste de calculs non valide.',
    frameSize: 'La taille de l’instant enregistré ne correspond pas à la grille de l’étude.',
  },
}
