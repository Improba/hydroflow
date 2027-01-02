import type { Texts } from '../index.ts'

export const home: Texts['home'] = {
  title: 'Études hydrauliques', intro: 'Ouvrez une étude locale, explorez un exemple ou consultez un calcul 2D enregistré.',
  create: 'Nouvelle étude', opening: 'Ouverture…', open: 'Ouvrir un fichier d’étude',
  examplesTitle: 'Exemples d’études', examplesIntro: 'Explorez le terrain et les données de chaque exemple.', offline: 'Disponibles hors ligne',
  loadingExamples: 'Chargement des exemples…', examplesFailed: 'Impossible de charger les exemples', openExample: 'Ouvrir l’exemple',
  softwareTest: 'Essai du logiciel', synthetic: 'Hydraulique synthétique',
  examples: {
    bridge: { title: 'Crue fictive sous un pont', description: 'Explorez une montée du débit entrant dans un chenal inventé, avec une sonde au pont.' },
    'fictional-wave': { title: 'Onde fictive de rupture de barrage', description: 'Suivez un lâcher d’eau dans une petite vallée synthétique. Exercice hors ligne.' },
    'lake-at-rest': { title: 'Lac au repos', description: 'Observez une surface d’eau immobile au-dessus d’un terrain synthétique irrégulier. Exemple hors ligne.' },
    'dummy-signal': { title: 'Grille synthétique', description: 'Vérifiez la chaîne d’exécution du logiciel avec des champs fictifs. Diagnostic du logiciel, hors ligne.' },
  },
  reyranTitle: 'Exercice fictif des gorges du Reyran',
  reyranIntro: 'Un lâcher d’eau fictif sur le terrain actuel. Ouvrez une étude JSON préparée du Reyran depuis votre ordinateur.',
  reyranOpen: 'Ouvrir l’étude préparée du Reyran',
  reyranFile: 'Choisissez un fichier préparé du Reyran, de base ou plus rugueux, qui correspond au manifeste de l’exemple. Pour une étude modifiée, utilisez « Ouvrir un fichier d’étude ».',
  savedTitle: 'Études enregistrées', savedIntro: 'Rouvrez une étude enregistrée par ce serveur local.', loadingSaved: 'Chargement des études enregistrées…',
  savedFailed: 'Impossible de charger les études enregistrées', savedNone: 'Aucune étude enregistrée', savedNoneHint: 'Créez une étude ou ouvrez un fichier d’étude JSON pour l’ajouter ici.',
  notOpened: file => `Impossible d’ouvrir ${file}.`,
  wrongFile: 'Vérifiez que le fichier est une étude HydroFlow au format JSON. Corrigez le problème signalé ou choisissez un autre fichier.',
}
