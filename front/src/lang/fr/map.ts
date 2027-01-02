import type { Texts } from '../index.ts'

export const map: Texts['map'] = {
  label: 'Carte de l’étude', legend: 'Légende de la carte', north: 'Le nord est en haut', planCanvas: 'Carte en plan, dessin local', plan: 'Carte en plan, Giro3D', relief: 'Carte en relief, Giro3D',
  rendering: 'Dessin de la carte…', noTerrain: 'Relief non disponible. Cette archive ne contient pas les altitudes du terrain. Affichage en plan.',
  noRelief: 'Relief non disponible. Cet appareil n’a pas pu dessiner le terrain. Affichage en plan.', reliefView: 'Relief · Vue du terrain · Échelle verticale × 1', local: 'Plan · Dessin local',
  titles: { depth: 'Hauteur d’eau', velocity: 'Vitesse', scalar: 'Signal', speed: 'Vitesse', extent: 'Zone inondée' },
  bands: {
    depth: ['< 0,25', '0,25 à 1', '1 à 3', '≥ 3'],
    velocity: ['< −3', '−3 à −1,5', '−1,5 à −0,5', '−0,5 à 0,5', '0,5 à 1,5', '1,5 à 3', '≥ 3'],
    scalar: ['Négatif', 'Nul', 'Positif'], speed: ['< 0,5', '0,5 à 1,5', '1,5 à 3', '≥ 3'], extent: ['Inondé'],
  },
  reduced: (cells, finest) => `Carte réduite : un point couvre ${cells} × ${cells} mailles (eau la plus forte, sol moyen). ${finest === 1 ? 'Zoomez pour le détail' : finest < cells ? `En zoomant, on descend à ${finest} × ${finest}` : 'Zoomer n’en montre pas plus'}`,
  dry: 'À sec', missing: 'Manquant', unknown: 'Inconnu', contours: interval => `Courbes de niveau tous les ${interval} m`,
  unverified: why => `Domaine d’emploi non vérifié · ${why}`, exclusion: 'Exclusion calée', noExclusion: 'Le masque calé n’exclut aucune maille',
  basemap: {
    off: 'Fond de carte désactivé', notice: 'Activer le Plan IGN envoie l’emprise de l’étude en Lambert-93 à la Géoplateforme de l’IGN.', extent: bounds => `${bounds} m (ouest, sud, est, nord)`,
    enable: 'Activer le Plan IGN', disable: 'Désactiver le fond de carte', loading: 'Chargement du Plan IGN', unavailable: 'Plan IGN non disponible. La carte locale reste disponible.', credit: 'Plan IGN © IGN · Licence Ouverte 2.0',
  },
}
